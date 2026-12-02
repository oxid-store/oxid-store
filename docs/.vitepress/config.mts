import { defineConfig } from 'vitepress'

export default defineConfig({
  base: '/oxid-store/',
  lang: 'pt-BR',
  title: 'OxidStore',
  description: 'E-commerce open-source, Docker-first, headless-first e nativo para IA em Rust + Loco.rs + WebAssembly.',
  ignoreDeadLinks: true,

  head: [
    ['link', { rel: 'icon', type: 'image/svg+xml', href: '/oxid-store/logo.svg' }],
    ['meta', { name: 'theme-color', content: '#DC2626' }],
  ],

  themeConfig: {
    logo: '/logo.svg',
    siteTitle: 'OxidStore',

    search: {
      provider: 'local',
      options: {
        translations: {
          button: {
            buttonText: 'Buscar',
            buttonAriaLabel: 'Buscar na documentação',
          },
          modal: {
            noResultsText: 'Nenhum resultado encontrado',
            resetButtonTitle: 'Limpar busca',
            footer: {
              selectText: 'abrir',
              navigateText: 'navegar',
              closeText: 'fechar',
            },
          },
        },
      },
    },

    nav: [
      { text: 'Início', link: '/' },
      { text: 'Arquitetura', link: '/ARCHITECTURE' },
      { text: 'Storefront', link: '/STOREFRONT_GUIDE' },
      { text: 'Plugins Wasm', link: '/PLUGINS_GUIDE' },
      { text: 'IA & MCP', link: '/AI_MCP_GUIDE' },
    ],

    sidebar: [
      {
        text: 'Introdução',
        items: [
          { text: 'Visão Geral', link: '/README' },
          { text: 'Arquitetura do Core', link: '/ARCHITECTURE' },
        ],
      },
      {
        text: 'Desenvolvimento',
        items: [
          { text: 'Guia de Storefront (Headless API)', link: '/STOREFRONT_GUIDE' },
          { text: 'Plugins WebAssembly (.oxid)', link: '/PLUGINS_GUIDE' },
        ],
      },
      {
        text: 'Inteligência Artificial',
        items: [
          { text: 'Administração via MCP', link: '/AI_MCP_GUIDE' },
        ],
      },
    ],

    socialLinks: [
      { icon: 'github', link: 'https://github.com/satodu/oxid-store' },
    ],

    editLink: {
      pattern: 'https://github.com/satodu/oxid-store/edit/main/docs/:path',
      text: 'Editar esta página no GitHub',
    },

    docFooter: {
      prev: 'Anterior',
      next: 'Próximo',
    },

    outline: {
      label: 'Nesta página',
    },

    footer: {
      message: 'Documentação open-source do OxidStore — Rust · Loco.rs · Extism Wasm · MCP',
      copyright: 'OxidStore',
    },
  },
})
