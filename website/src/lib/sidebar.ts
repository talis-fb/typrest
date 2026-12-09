// Builds the Starlight sidebar from the folders under src/content/docs/docs/: each folder is a
// group and each page's URL follows its path. An optional `_meta.yml` in a folder sets the group
// label, the order of its pages and subfolders, and extra links; see docs/development/website.md.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { parse } from 'yaml';

import { repoFile } from '../config.ts';

const DOCS_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../content/docs/docs');
const PAGE_EXT = /\.mdx?$/;

interface Meta {
  label?: string;
  collapsed?: boolean;
  pages?: string[];
  links?: { label: string; link?: string; repoFile?: string }[];
}

type SidebarItem =
  | string
  | { label: string; link: string; attrs?: Record<string, string> }
  | { label: string; collapsed?: boolean; items: SidebarItem[] };

function readMeta(dir: string): Meta {
  const file = path.join(dir, '_meta.yml');
  return fs.existsSync(file) ? (parse(fs.readFileSync(file, 'utf8')) ?? {}) : {};
}

const titleCase = (name: string): string => name.replace(/-/g, ' ').replace(/^./, (c) => c.toUpperCase());

/** The sidebar items for one folder: its pages and subfolders in `pages` order, then its links. */
function folderItems(dir: string, slug: string): SidebarItem[] {
  const meta = readMeta(dir);
  const children = new Map<string, SidebarItem>();

  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (entry.name.startsWith('_')) continue;
    if (entry.isDirectory()) {
      const sub = path.join(dir, entry.name);
      const subMeta = readMeta(sub);
      children.set(entry.name, {
        label: subMeta.label ?? titleCase(entry.name),
        collapsed: subMeta.collapsed,
        items: folderItems(sub, `${slug}/${entry.name}`),
      });
    } else if (PAGE_EXT.test(entry.name)) {
      const name = entry.name.replace(PAGE_EXT, '');
      children.set(name, name === 'index' ? slug : `${slug}/${name}`);
    }
  }

  const missing = (meta.pages ?? []).filter((name) => !children.has(name));
  if (missing.length > 0) {
    throw new Error(`${path.join(dir, '_meta.yml')}: no page or folder named ${missing.join(', ')}`);
  }
  const listed = meta.pages ?? [];
  const rest = [...children.keys()].filter((name) => !listed.includes(name)).sort();

  const links = (meta.links ?? []).map(({ label, link, repoFile: file }) => {
    const href = file ? repoFile(file) : link!;
    return /^https?:/.test(href) ? { label, link: href, attrs: { target: '_blank' } } : { label, link: href };
  });

  return [...[...listed, ...rest].map((name) => children.get(name)!), ...links];
}

export const docsSidebar = (): SidebarItem[] => folderItems(DOCS_DIR, 'docs');
