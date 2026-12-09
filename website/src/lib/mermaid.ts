// Mermaid configuration for the docs pages, passed to astro-mermaid in astro.config.mjs.
//
// Colors and fonts come from the Starlight tokens in brand/starlight/typrest.css, which stays the
// only source of brand colors. Mermaid's theme variables cannot hold `var()` colors (it computes
// shades from them), so the colors are set in `themeCSS`, which Mermaid appends after its theme
// styles inside each diagram. The tokens switch with `data-theme`, so one stylesheet serves both
// the light and the dark theme.
const themeCSS = `
  .node rect, .node circle, .node ellipse, .node polygon, .node path {
    fill: var(--sl-color-gray-6);
    stroke: var(--sl-color-gray-4);
  }
  .cluster rect {
    fill: none;
    stroke: var(--sl-color-gray-4);
    stroke-dasharray: 4 3;
  }
  .label, .label text, span {
    color: var(--sl-color-white);
    fill: var(--sl-color-white);
  }
  .cluster-label span {
    color: var(--sl-color-gray-2);
    font-family: var(--sl-font-mono);
  }
  .flowchart-link, .edgePaths .path {
    stroke: var(--sl-color-gray-3);
  }
  .marker, .marker.cross, .arrowheadPath {
    fill: var(--sl-color-gray-3);
    stroke: var(--sl-color-gray-3);
  }
  .edgeLabel, .edgeLabel p, .labelBkg {
    background-color: var(--sl-color-bg);
    color: var(--sl-color-gray-2);
  }
  .edgeLabel rect {
    fill: var(--sl-color-bg);
    opacity: 1;
  }
`;

export const mermaidConfig = {
  // The default "neo" look adds drop shadows; the brand uses flat shapes.
  look: 'classic',
  // Unlike colors, the font family is inserted into the CSS as is.
  themeVariables: { fontFamily: 'var(--sl-font)' },
  themeCSS,
  flowchart: {
    // Size nodes to their text: Mermaid's defaults widen short labels and wrap longer ones at
    // 120px, which makes diagrams wider and splits addresses such as `POST /hello-world`.
    minNodeWidth: 0,
    wrappingWidth: 200,
  },
};
