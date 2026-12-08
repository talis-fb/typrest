//! `typrest render`: renders one template of the project to a PDF file.

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use serde_json::Value;
use tracing::{error, info};
use typrest_core::{
    CompilationDiagnostic, CompilationError, Document, PdfCompiler, RenderError, RenderRequest,
    RenderService, TemplateId, TemplateLoader, TemplateRegistry, TemplateRegistryError,
    TypstCompiler, ValidationError,
};

use crate::args::{ColorChoice, LogFormat, PayloadSource};
use crate::config::{ProjectConfig, load_config};
use crate::http::handlers::render_template::render_error_kind;
use crate::loader::filesystem::FilesystemLoader;
use crate::logging::compiler_diagnostics;
use crate::package::universal_package::UniversePackageRepository;
use crate::render_executor::BlockingRenderExecutor;

const CONTEXT: &str = "render";
const MAX_SUGGESTIONS: usize = 3;
const OUTPUT_TEMP_PREFIX: &str = ".typrest-render-";

pub(crate) struct RenderCommand {
    pub template: String,
    pub output: PathBuf,
    pub payload: Option<String>,
    pub payload_file: Option<PayloadSource>,
}

/// Why the command failed, as reported by its closing `render.failed` event.
struct Failure {
    error_kind: &'static str,
    /// Absent when the details were already reported as separate events.
    detail: Option<String>,
    /// Present only when compilation ran.
    latency_ms: Option<u64>,
}

impl Failure {
    fn new(error_kind: &'static str, detail: impl Into<Option<String>>) -> Self {
        Self {
            error_kind,
            detail: detail.into(),
            latency_ms: None,
        }
    }
}

pub(crate) async fn run_render(
    log_format: LogFormat,
    color: ColorChoice,
    command: RenderCommand,
) -> bool {
    let template = match TemplateId::new(command.template.clone()) {
        Ok(template) => template,
        Err(error) => {
            report_failure(None, Failure::new("invalid_template_id", error.to_string()));
            return false;
        }
    };

    // Cheap inputs are checked before project discovery and any compilation.
    let payload = match check_output(&command.output).and_then(|()| read_payload(&command)) {
        Ok(payload) => payload,
        Err(failure) => {
            report_failure(Some(&template), failure);
            return false;
        }
    };

    // A configuration failure is reported by `config.load.failed`, as for the other commands.
    let Some(config) = load_config() else {
        return false;
    };

    let diagnostics = Diagnostics {
        log_format,
        color,
        templates_root: &config.templates_root,
        template: &template,
    };
    match render(&config, &diagnostics, payload, &command.output).await {
        Ok(()) => true,
        Err(failure) => {
            report_failure(Some(&template), failure);
            false
        }
    }
}

async fn render(
    config: &ProjectConfig,
    diagnostics: &Diagnostics<'_>,
    payload: Value,
    output: &Path,
) -> Result<(), Failure> {
    let template = diagnostics.template;
    let loader = FilesystemLoader::new(&config.templates_root);

    // `load` alone would accept folders that `serve` never routes, so resolve through `list`.
    let templates = loader
        .list()
        .await
        .map_err(|source| diagnostics.registry_error(TemplateRegistryError::List { source }))?;
    if !templates.contains(template) {
        return Err(Failure::new(
            "template_not_found",
            not_found_detail(template, &templates),
        ));
    }

    let packages = Arc::new(UniversePackageRepository::new(
        &config.package_cache_dir,
        CONTEXT,
    ));
    let compiler: Arc<dyn PdfCompiler> =
        Arc::new(TypstCompiler::new().with_package_repository(packages));
    let registry = TemplateRegistry::prepare_one(&loader, &compiler, template)
        .await
        .map_err(|error| diagnostics.registry_error(error))?;
    let executor = Arc::new(BlockingRenderExecutor::new(config.render_limits));
    let service = RenderService::new(registry, compiler, executor);

    let started_at = Instant::now();
    let result = service
        .render(RenderRequest::new(template.clone(), payload))
        .await;
    let latency_ms = started_at.elapsed().as_millis() as u64;

    let document = result.map_err(|error| diagnostics.render_error(&error, latency_ms))?;
    for warning in document.warnings() {
        diagnostics.compiler("compile", warning);
    }
    write_output(output, &document).map_err(|error| Failure {
        latency_ms: Some(latency_ms),
        ..output_failure(output, &error)
    })?;

    let pdf_size = document.bytes().len();
    info!(
        event = "render.completed",
        context = CONTEXT,
        template = %template,
        output = %output.display(),
        pdf_size,
        latency_ms,
        warning_count = document.warnings().len(),
        status = "ok",
        "rendered `{template}` to {} ({} KB, {latency_ms} ms)",
        output.display(),
        pdf_size.div_ceil(1024)
    );
    Ok(())
}

/// Reports compiler diagnostics for the one template being rendered.
struct Diagnostics<'a> {
    log_format: LogFormat,
    color: ColorChoice,
    templates_root: &'a Path,
    template: &'a TemplateId,
}

impl Diagnostics<'_> {
    /// The user is the template author on their own machine, so pretty output keeps excerpts.
    fn compiler(&self, stage: &'static str, value: &CompilationDiagnostic) {
        if self.log_format == LogFormat::Pretty {
            compiler_diagnostics::write(
                self.color,
                self.templates_root,
                Some(self.template),
                value,
            );
        } else {
            compiler_diagnostics::trace(
                self.log_format,
                CONTEXT,
                stage,
                Some(self.template),
                value,
            );
        }
    }

    fn registry_error(&self, error: TemplateRegistryError) -> Failure {
        let template = self.template;
        match error {
            TemplateRegistryError::List { source } => {
                error!(
                    event = "compiler.diagnostic",
                    context = CONTEXT,
                    stage = "load",
                    diagnostic_message = %source,
                    "{source}"
                );
                Failure::new("template_load_failed", None)
            }
            TemplateRegistryError::Load { source, .. } => {
                error!(
                    event = "compiler.diagnostic",
                    context = CONTEXT,
                    stage = "load",
                    template = %template,
                    diagnostic_message = %source,
                    "template `{template}`: {source}"
                );
                Failure::new("template_load_failed", None)
            }
            TemplateRegistryError::Prepare { source, .. } => {
                for value in source.report().diagnostics() {
                    self.compiler("prepare", value);
                }
                Failure::new("template_prepare_failed", None)
            }
            // Warmup errors: `prepare_one` skips warmup and never returns them.
            error @ (TemplateRegistryError::SamplePayload { .. }
            | TemplateRegistryError::Warmup { .. }
            | TemplateRegistryError::WarmupAborted { .. }) => {
                Failure::new("template_prepare_failed", error.to_string())
            }
        }
    }

    fn render_error(&self, error: &RenderError, latency_ms: u64) -> Failure {
        let template = self.template;
        let mut failure = Failure::new(render_error_kind(error), None);
        match error {
            RenderError::ValidationError(violations) => {
                for violation in violations {
                    let field = violation.field.as_str();
                    let issue = loggable_issue(violation);
                    error!(
                        event = "render.validation.violation",
                        context = CONTEXT,
                        template = %template,
                        field,
                        issue,
                        "{field}: {issue}"
                    );
                }
            }
            RenderError::CompilationError(compilation_error) => {
                let stage = match compilation_error {
                    CompilationError::Failed(_) => "compile",
                    CompilationError::ExportFailed(_) => "export",
                };
                for value in compilation_error.report().diagnostics() {
                    self.compiler(stage, value);
                }
                failure.latency_ms = Some(latency_ms);
            }
            RenderError::ExecutionFailed { message } => {
                failure.detail = Some(message.clone());
                failure.latency_ms = Some(latency_ms);
            }
            RenderError::TemplateNotFound(_) | RenderError::Overloaded => {
                failure.detail = Some(error.to_string());
            }
        }
        failure
    }
}

/// An enum violation quotes the rejected value, and no log event may contain the payload.
fn loggable_issue(violation: &ValidationError) -> &str {
    const ENUM_ISSUE: &str = "invalid enum value";

    if violation.issue.starts_with(ENUM_ISSUE) {
        ENUM_ISSUE
    } else {
        &violation.issue
    }
}

fn report_failure(template: Option<&TemplateId>, failure: Failure) {
    let subject = template
        .map(|template| format!(" `{template}`"))
        .unwrap_or_default();
    let detail = failure
        .detail
        .map(|detail| format!(": {detail}"))
        .unwrap_or_default();
    let error_kind = failure.error_kind;
    error!(
        event = "render.failed",
        context = CONTEXT,
        template = template.map(TemplateId::as_str),
        error_kind,
        latency_ms = failure.latency_ms,
        status = "error",
        "failed to render{subject}: {error_kind}{detail}"
    );
}

fn read_payload(command: &RenderCommand) -> Result<Value, Failure> {
    let bytes = match (&command.payload, &command.payload_file) {
        // An empty inline payload is invalid JSON, unlike an empty file or stream.
        (Some(inline), _) => return parse_payload(inline.as_bytes()),
        (None, Some(PayloadSource::Path(path))) => fs::read(path).map_err(|error| {
            Failure::new(
                "payload_read_failed",
                format!("cannot read {}: {error}", path.display()),
            )
        })?,
        (None, Some(PayloadSource::Stdin)) => {
            let mut bytes = Vec::new();
            io::stdin()
                .lock()
                .read_to_end(&mut bytes)
                .map_err(|error| {
                    Failure::new("payload_read_failed", format!("cannot read stdin: {error}"))
                })?;
            bytes
        }
        (None, None) => Vec::new(),
    };

    if bytes.is_empty() {
        Ok(Value::Object(serde_json::Map::new()))
    } else {
        parse_payload(&bytes)
    }
}

fn parse_payload(bytes: &[u8]) -> Result<Value, Failure> {
    serde_json::from_slice(bytes).map_err(|error| Failure::new("invalid_json", error.to_string()))
}

fn output_directory(output: &Path) -> &Path {
    match output.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    }
}

/// Rejects, before compiling, a destination that cannot or must not be replaced by a rename.
fn check_output(output: &Path) -> Result<(), Failure> {
    let directory = output_directory(output);
    if !directory.is_dir() {
        return Err(Failure::new(
            "output_write_failed",
            format!("{} is not an existing directory", directory.display()),
        ));
    }
    // Renaming over a device such as `/dev/null` would replace the device itself.
    if fs::metadata(output).is_ok_and(|metadata| !metadata.is_file()) {
        return Err(Failure::new(
            "output_write_failed",
            format!("{} is not a regular file", output.display()),
        ));
    }
    Ok(())
}

fn output_failure(output: &Path, error: &io::Error) -> Failure {
    Failure::new(
        "output_write_failed",
        format!("cannot write {}: {error}", output.display()),
    )
}

/// Replaces `output` atomically, so a failure never truncates an existing PDF.
fn write_output(output: &Path, document: &Document) -> io::Result<()> {
    let mut builder = tempfile::Builder::new();
    builder.prefix(OUTPUT_TEMP_PREFIX);
    // Temporary files default to `0600`. Request what a plain create does; the umask applies.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o666));
    }

    let mut file = builder.tempfile_in(output_directory(output))?;
    file.write_all(document.bytes())?;
    file.persist(output).map_err(|error| error.error)?;
    Ok(())
}

fn not_found_detail(template: &TemplateId, templates: &[TemplateId]) -> String {
    let suggestions = close_ids(template, templates);
    if suggestions.is_empty() {
        format!("template `{template}` was not found")
    } else {
        format!(
            "template `{template}` was not found; did you mean {}?",
            suggestions
                .iter()
                .map(|id| format!("`{id}`"))
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

/// The closest known IDs within a third of the requested ID's length, and at least two edits.
fn close_ids<'a>(template: &TemplateId, templates: &'a [TemplateId]) -> Vec<&'a TemplateId> {
    let limit = (template.as_str().len() / 3).max(2);
    let mut candidates = templates
        .iter()
        .map(|id| {
            let distance = strsim::damerau_levenshtein(template.as_str(), id.as_str());
            (distance, id)
        })
        .filter(|(distance, _)| *distance <= limit)
        .collect::<Vec<_>>();
    candidates.sort();
    candidates
        .into_iter()
        .take(MAX_SUGGESTIONS)
        .map(|(_, id)| id)
        .collect()
}

#[cfg(test)]
mod tests {
    use typrest_core::{TemplateId, ValidationError};

    use super::{close_ids, loggable_issue};

    fn id(value: &str) -> TemplateId {
        TemplateId::new(value).unwrap()
    }

    #[test]
    fn suggests_at_most_three_close_ids_nearest_first() {
        let templates = ["invoice-a", "invoice-b", "invoice-c", "invoices", "resume"].map(id);

        let suggestions = close_ids(&id("invoice"), &templates);

        assert_eq!(
            suggestions,
            [&id("invoices"), &id("invoice-a"), &id("invoice-b")]
        );
    }

    #[test]
    fn suggests_nothing_for_an_unrelated_id() {
        assert!(close_ids(&id("receipt"), &[id("hello-world")]).is_empty());
    }

    #[test]
    fn enum_violations_are_logged_without_the_rejected_value() {
        let violation = ValidationError::new("$.plan", "invalid enum value \"secret\"");

        assert_eq!(loggable_issue(&violation), "invalid enum value");
    }
}
