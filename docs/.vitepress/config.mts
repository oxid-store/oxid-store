import { defineConfig } from 'vitepress'

export default defineConfig({
  base: '/oxid-store/',
  lang: 'en-US',
  title: 'OxidStore',
  description: 'Open-source, Docker-first, headless-first, and AI-native e-commerce built with Rust, Loco.rs, and WebAssembly.',
  ignoreDeadLinks: true,

  head: [
    ['link', { rel: 'icon', type: 'image/svg+xml', href: '/oxid-store/logo.svg' }],
    ['meta', { name: 'theme-color', content: '#DC2626' }],
    ['link', { rel: 'preconnect', href: 'https://fonts.googleapis.com' }],
    ['link', { rel: 'preconnect', href: 'https://fonts.gstatic.com', crossorigin: '' }],
    [
      'link',
      {
        rel: 'stylesheet',
        href: 'https://fonts.googleapis.com/css2?family=Archivo+Black&family=JetBrains+Mono:wght@400;500&family=Space+Grotesk:wght@400;500;600;700&display=swap',
      },
    ],
  ],

  themeConfig: {
    logo: '/logo.svg',
    siteTitle: 'OxidStore',

    search: {
      provider: 'local',
    },

    nav: [
      { text: 'Home', link: '/' },
      { text: 'Architecture', link: '/ARCHITECTURE' },
      { text: 'Storefront', link: '/STOREFRONT_GUIDE' },
      { text: 'Wasm Plugins', link: '/PLUGINS_GUIDE' },
      { text: 'AI & MCP', link: '/AI_MCP_GUIDE' },
    ],

    sidebar: [
      {
        text: 'Introduction',
        items: [
          { text: 'Overview', link: '/README' },
          { text: 'Core Architecture', link: '/ARCHITECTURE' },
        ],
      },
      {
        text: 'Development',
        items: [
          { text: 'Storefront Guide (Headless API)', link: '/STOREFRONT_GUIDE' },
          { text: 'WebAssembly Plugins (.oxid)', link: '/PLUGINS_GUIDE' },
        ],
      },
      {
        text: 'Artificial Intelligence',
        items: [
          { text: 'AI Administration via MCP', link: '/AI_MCP_GUIDE' },
        ],
      },
    ],

    socialLinks: [
      { icon: 'github', link: 'https://github.com/satodu/oxid-store' },
    ],

    editLink: {
      pattern: 'https://github.com/satodu/oxid-store/edit/main/docs/:path',
      text: 'Edit this page on GitHub',
    },

    outline: {
      label: 'On this page',
    },

    footer: {
      message: 'Open-source documentation for OxidStore — Rust · Loco.rs · Extism Wasm · MCP',
      copyright: 'OxidStore',
    },
  },
})
