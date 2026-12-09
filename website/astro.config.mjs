import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import tailwindcss from '@tailwindcss/vite';
import icon from 'astro-icon';
import mermaid from 'astro-mermaid';
import starlightLinksValidator from 'starlight-links-validator';
import starlightLlmsTxt from 'starlight-llms-txt';

import { REPO_URL, REPO_BRANCH, SITE_URL, SITE_NAME, SITE_DESCRIPTION, SITE_INDEXABLE, repoFile } from './src/config.ts';
import { headTags } from './src/lib/head.ts';
import { mermaidConfig } from './src/lib/mermaid.ts';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

export default defineConfig({
  site: SITE_URL,
  output: 'static',

  integrations: [
    icon({ include: { tabler: ['arrow-right', 'brand-github', 'copy', 'device-laptop', 'moon', 'sun'] } }),
    // Renders ```mermaid fences in the browser. It must come before starlight(), and it follows
    // the `data-theme` attribute.
    mermaid({ autoTheme: true, enableLog: false, mermaidConfig }),
    starlight({
      title: SITE_NAME,
      description: SITE_DESCRIPTION,
      logo: {
        light: '../brand/logos/typrest-logo-horizontal.svg',
        dark: '../brand/logos/typrest-logo-horizontal-inverse.svg',
        replacesTitle: true,
      },
      favicon: '/favicon.svg',
      // The landing layout renders the same tags; see src/lib/head.ts.
      head: headTags.map(({ tag, attrs }) => ({ tag, attrs })),
      // Order matters: brand/starlight/typrest.css is the only source of Starlight colors and
      // must load last.
      customCss: ['./src/styles/fonts.css', './src/styles/global.css', '../brand/starlight/typrest.css'],
      components: {
        Head: './src/components/starlight/Head.astro',
      },
      social: [{ icon: 'github', label: 'GitHub', href: REPO_URL }],
      editLink: { baseUrl: `${REPO_URL}/edit/${REPO_BRANCH}/website/` },
      // The landing layout provides the site-wide 404 page.
      disable404Route: true,
      // One group per folder under src/content/docs/docs/. Pages are ordered by their
      // `sidebar.order` frontmatter, then alphabetically.
      sidebar: [
        'docs',
        { label: 'Start here', items: [{ autogenerate: { directory: 'docs/start-here' } }] },
        { label: 'Using Typrest', items: [{ autogenerate: { directory: 'docs/using' } }] },
        { 
          label: 'Reference', 
          items: [
            { autogenerate: { directory: 'docs/reference' } },
          ],
        },
        { 
          label: 'Project', 
          items: [
            { autogenerate: { directory: 'docs/project' } },
            { label: 'Contributing', link: repoFile('CONTRIBUTING.md'), attrs: { target: '_blank' } },
          ],
        },
      ],
      plugins: [
        starlightLinksValidator({
          // Pages outside Starlight, rendered by src/pages/.
          exclude: ['/', '/examples/', '/examples/**', '/llms-full.txt'],
        }),
        // /llms.txt and /llms-full.txt for AI agents. Only once the site is indexable:
        // until then robots.txt keeps agent fetchers out.
        ...(SITE_INDEXABLE ? [starlightLlmsTxt({ projectName: SITE_NAME })] : []),
      ],
    }),
  ],

  vite: {
    plugins: [tailwindcss()],
    resolve: {
      alias: {
        '~': path.resolve(__dirname, './src'),
        '@brand': path.resolve(__dirname, '../brand'),
      },
    },
    server: {
      // Brand assets live outside website/.
      fs: { allow: ['.', '../brand'] },
    },
  },
});
