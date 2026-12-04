import { defineConfig } from 'vitepress'

export default defineConfig({
  base: '/oxid-store/',
  lang: 'en-US',
  title: 'OxidStore',
  description: 'Open-source, Docker-first, headless-first, and AI-native e-commerce built with Rust, Loco.rs, and WebAssembly.',
  appearance: 'force-dark',
  ignoreDeadLinks: true,

  head: [
    ['link', { rel: 'icon', type: 'image/svg+xml', href: '/oxid-store/logo.svg' }],
    ['meta', { name: 'theme-color', content: '#A31C1B' }],
    ['link', { rel: 'preconnect', href: 'https://fonts.googleapis.com' }],
    ['link', { rel: 'preconnect', href: 'https://fonts.gstatic.com', crossorigin: '' }],
    [
      'link',
      {
        rel: 'stylesheet',
        href: 'https://fonts.googleapis.com/css2?family=Archivo+Black&family=JetBrains+Mono:wght@400;500&family=Noto+Sans+JP:wght@300;700&family=Space+Grotesk:wght@400;500;600;700&display=swap',
      },
    ],
  ],

  themeConfig: {
    logo: '/logo.svg',
    siteTitle: 'OXIDSTORE',

    search: {
      provider: 'local',
    },

    nav: [
      { text: 'Home', link: '/' },
      { text: 'Deploy', link: '/DEPLOY_GUIDE' },
      { text: 'Storefront', link: '/STOREFRONT_GUIDE' },
      { text: 'Plugins', link: '/PLUGINS_GUIDE' },
      { text: 'Security', link: '/SECURITY' },
      { text: 'AI & MCP', link: '/AI_MCP_GUIDE' },
      { text: 'Contribute', link: '/CONTRIBUTING_GUIDE' },
    ],

    sidebar: [
      {
        text: '01 · Overview',
        items: [
          { text: 'Documentation Index', link: '/README' },
          { text: 'Core Architecture', link: '/ARCHITECTURE' },
          { text: 'Roadmap', link: '/ROADMAP' },
          { text: 'Security & Hardening', link: '/SECURITY' },
        ],
      },
      {
        text: '02 · User Journeys',
        items: [
          { text: 'Store Owner · Daily Use', link: '/OWNER_GUIDE' },
          { text: 'Store Owner · Production Deploy', link: '/DEPLOY_GUIDE' },
          { text: 'Storefront Dev · Headless API', link: '/STOREFRONT_GUIDE' },
          { text: 'API Reference · OpenAPI', link: '/API' },
          { text: 'Plugin Author · Wasm (.oxid)', link: '/PLUGINS_GUIDE' },
          { text: 'Integrations · Webhooks & Events', link: '/WEBHOOKS_GUIDE' },
          { text: 'Core Contributor · System Dev', link: '/CONTRIBUTING_GUIDE' },
        ],
      },
      {
        text: '03 · AI-Native Operations',
        items: [
          { text: 'AI Administration (MCP)', link: '/AI_MCP_GUIDE' },
        ],
      },
    ],

    socialLinks: [
      { icon: 'github', link: 'https://github.com/oxid-store/oxid-store' },
    ],

    editLink: {
      pattern: 'https://github.com/oxid-store/oxid-store/edit/main/docs/:path',
      text: 'Edit this page on GitHub',
    },

    outline: {
      level: [2, 3],
      label: 'On this page',
    },

    footer: {
      message: 'OXIDSTORE · RUST · LOCO.RS · EXTISM WASM · NATIVE MCP',
      copyright: 'Open-Source E-Commerce Platform',
    },
  },
})
