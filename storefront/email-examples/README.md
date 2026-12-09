# Exemplos de e-mail para um tema

Estes arquivos **não estão ativos**: o storefront de exemplo usa o texto do Admin. Para usar um deles,
copie para `public/emails/` do seu tema (vira `emails/` no zip do tema) e ajuste o visual.

Cada arquivo `<chave>.html` aqui substitui o visual do e-mail de mesmo nome. A chave é a mesma que a
tela **E-mails** do Admin mostra: `order.pending_payment`, `order.paid`, `order.shipped`,
`order.delivered`, `order.canceled`, `order.processing`, `order.returned`, `order.refunded`,
`downloads`, `subscription.past_due`, `subscription.suspended`,
`subscription.canceled`, `password_reset`, `sign_in_code`.

- `_layout.html` envolve os outros arquivos: o texto do arquivo entra no lugar de `{content}`.
- Variáveis de cada e-mail: `{order}`, `{total}`, `{plan}`, `{code}`, `{link}`, `{downloads}`. Valem
  também `{store}`, `{color}`, `{logo}`, `{logo_url}`, `{subject}` e `{extra}` (código de rastreio ou
  links de download, quando houver).
- Os valores entram escapados. Nada neste arquivo executa. Dentro de um atributo (como `href`) use
  a variante `{link_attr}`, que só escapa o valor, em vez de `{link}`.
- Use CSS inline e tabelas: clientes de e-mail ignoram folhas de estilo e `flex`.
- O assunto e o texto puro vêm do Admin (ou do texto padrão).
- A pasta `emails/` do tema é lida pelo núcleo e nunca é servida ao público.
