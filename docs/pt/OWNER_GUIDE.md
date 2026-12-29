# Guia do dono da loja {#store-owner-guide}

Uso do dia a dia de uma loja OxidStore. Para instalar, siga o
[Guia de deploy](./DEPLOY_GUIDE.md). Tudo o que está abaixo acontece no Admin, em `/admin`.

## Primeiro dia {#first-day}

1. **Entre.** O Admin pode pedir um código enviado por e-mail em um dispositivo novo.
2. **Segurança e e-mail:** configure o SMTP e envie um teste. Os códigos de acesso, os links de
   redefinição de senha e as atualizações de pedido dependem disso.
3. **Config:** nome da loja, moeda, idioma, CEP de origem do frete e scripts de analytics. A
   tela tem abas (Loja, Checkout e pagamentos, Frete, Avisos, Aparência e conta,
   Sistema); a barra **Salvar dados da loja** fica no rodapé das quatro primeiras.
4. **Privacidade:** revise a política de privacidade e os termos. Os textos padrão são um ponto de
   partida, não aconselhamento jurídico.
5. **Plugins:** instale o que você precisa para pagamento e frete, preencha as configurações e
   ative. Leia o que cada plugin pede para acessar antes de ativá-lo.
6. **Vitrine:** mantenha o tema que já vem incluso ou envie o seu.
7. Faça um pedido de teste do começo ao fim antes de divulgar a loja.

## Catálogo {#catalog}

- Um **produto** tem uma ou mais **variantes**. Preço e estoque pertencem à variante, identificada
  pelo SKU.
- Só produtos **ativos** aparecem na loja. Os rascunhos ficam só para você revisar.
- As **Coleções** são as categorias da loja: agrupam produtos para menus e para a página inicial. Coloque uma dentro de outra (até três níveis) e dê uma imagem a ela; a página da categoria mostra também o que está nas subcategorias. A **Mídia** guarda suas imagens.
- Preencha imagens, descrição, peso e dimensões (as cotações de frete usam esses dados), e NCM e GTIN
  se suas notas fiscais precisarem.

### Produtos afiliados {#affiliate-products}

Em **Produtos**, escolha **Afiliado (marketplace)** ao criar ou editar um produto. Cole o link
completo gerado pelo marketplace, incluindo os parâmetros de rastreamento. No editor, adicione a
descrição em **Geral & SEO** e as fotos em **Fotos / Galeria**. Defina o status como **Ativo** para
publicar. O marketplace cuida da compra, do pagamento, do frete e da comissão. O produto afiliado
dispensa SKU, preço, estoque e plugin de pagamento.

Para mostrar o preço do marketplace na sua loja, adicione uma variante com o preço. A variante pode ter
um link próprio; vazio usa o link do produto. O botão sempre leva ao marketplace, nunca ao seu carrinho.

#### Preços da Shopee sempre atualizados {#shopee-prices-kept-up-to-date}

O [plugin de afiliados da Shopee](https://github.com/oxid-store/oxid-store-plugin-affiliate-shopee/releases)
preenche o preço para você. Criar a variante a partir do link exige o OxidStore 0.0.26-beta ou mais novo
e o plugin 0.3.0 ou mais novo. Também é preciso ter acesso à API de afiliados da Shopee (App ID e Secret key).

1. Em **Plugins**, instale o `affiliate-shopee.oxid`, revise o que ele pede e aprove.
2. Cole o **App ID** e a **Secret key** nas configurações do plugin e ative.
3. Crie um produto **Afiliado (marketplace)**, cole o link da Shopee (o link curto
   `s.shopee.com.br` funciona) e salve sem variantes.
4. Na próxima execução, que acontece a cada hora, o plugin cria uma variante com o preço do anúncio.
   Cada execução cuida de até 10 anúncios, no máximo 5 deles novos, então uma lista longa leva
   algumas horas.

Bom saber:

- A Shopee informa só o menor e o maior preço do anúncio, não o preço de cada opção. A variante
  criada pelo plugin mostra o **menor** preço.
- Se você criar várias variantes para o mesmo anúncio, o plugin só as atualiza quando o menor e o
  maior preço são iguais. Se forem diferentes, os preços ficam por sua conta.
- Nas variantes criadas à mão, use o SKU `SHOPEE-<número do item>` ou
  `SHOPEE-<número do item>-<opção>`. Outros SKUs não são alterados.
- O plugin só altera produtos afiliados. Seu estoque e seus preços próprios não mudam.
- Se você usou a versão 0.1.0, atualize: ela podia sobrescrever o preço e o estoque de produtos comuns.
  Procure em **Auditoria** as mudanças feitas por `affiliate-shopee`.

### A partir de uma planilha {#from-a-spreadsheet}

Conecte uma IA em **IA / MCP** e peça para ela importar seu arquivo. Ela mostra uma prévia, você confirma
e os produtos novos chegam como rascunho. **Importações** lista cada execução e permite desfazê-la. Veja
[Importando planilhas](./AI_MCP_GUIDE.md#importing-spreadsheets).

### Preço sob consulta {#price-on-request}

Marque **Preço sob consulta** no formulário do produto para esconder o preço. O produto não pode ser comprado
online; o botão leva o cliente ao **Link para pedir preços**, em **Config**. Ele pode ser:

- WhatsApp: `https://wa.me/5511999999999` (código do país e DDD, só dígitos).
- E-mail: `mailto:loja@exemplo.com.br`. A mensagem já abre com o nome e o link do produto preenchidos.
- Sua página de chat ou de contato: `https://your-store.com/contact`.

O link aceita `https://`, `http://`, `mailto:` e `tel:`, com até 500 caracteres. A loja
troca `{product}` pelo nome do produto, `{url}` pelo endereço da página do produto e `{slug}` pelo
identificador dele, por exemplo `https://your-store.com/contact?item={product}`. Links web abrem em uma
nova aba. Lojas que já tinham um número de WhatsApp continuam funcionando: ele virou um link `https://wa.me/...`.

### Cupons para parte da loja {#coupons-for-part-of-the-store}

Em **Cupons**, escolha **Vale para**: a loja toda, produtos específicos, produtos com uma tag ou
categorias. Por exemplo, 20% de desconto em tudo com a tag `retro`, ou R$ 10 de desconto na categoria
Super Nintendo. Só os itens correspondentes na sacola recebem desconto, e o pedido mínimo conta só esses
itens. Se nada na sacola corresponder, o cliente vê que o cupom não se aplica. Produtos com
preço sob consulta ou vendidos só por assinatura nunca recebem desconto. Os cupons que você já tem continuam
valendo para a loja toda.

### Primeira compra e usos por cliente {#first-purchase-and-uses-per-customer}

Em **Cupons**, ative **Somente primeira compra** para um cupom de boas-vindas: ele funciona para um cliente que ainda não tem pedido pago. **Usos por cliente** limita quantos pedidos do mesmo cliente podem usar um cupom (vazio significa sem limite). Pedidos cancelados não contam. Clientes logados são reconhecidos pela conta; os demais, pelo e-mail digitado no checkout. O cupom é verificado quando o pedido é feito, então o carrinho o aceita e um cliente que não se qualifica vê uma mensagem clara no checkout. As pessoas podem usar vários endereços de e-mail, então isso reduz o abuso, mas não impede quem está determinado.

### Links de cupom {#coupon-links}

Adicione `?cupom=CODE` a qualquer endereço da loja, por exemplo `https://your-store.com/?cupom=WELCOME10`. O
cupom é aplicado quando o cliente adiciona um produto. Se houver pedido mínimo, ele espera até o carrinho
atingi-lo.

## Pedidos {#orders}

1. Um pedido novo aguarda pagamento. Os plugins de pagamento o confirmam; caso contrário, mude o status você mesmo.
2. Embale e adicione um **envio** com transportadora e código de rastreio. O cliente o vê na
   conta dele.
3. Responda às dúvidas em **Mensagens**.

### Notas fiscais (NF-e) {#invoices}

A loja não emite notas: quem emite é o seu ERP. Para conectar um, instale o plugin dele e aprove o
acesso aos dados de nota fiscal, que incluem o CPF ou CNPJ do cliente, e ligue **Configurações →
Checkout → Pedir CPF/CNPJ em todo checkout**. Cite o ERP na política de privacidade. A nota aparece
no pedido no Admin e na página do pedido do cliente, que recebe um e-mail quando ela é autorizada.
Você também pode registrar ou corrigir uma nota à mão no pedido. Quando o cliente apaga a conta, os
links do DANFE e do XML são removidos; número e chave ficam como registro fiscal.

### Avaliações {#reviews}

Abra **Avaliações** e ative **Aceitar avaliações de clientes** (começa desligado). Só um cliente logado
que recebeu o produto (digital: basta estar pago) pode avaliá-lo, uma vez, com 1 a 5 estrelas, um texto e até 3 fotos. Nada
aparece na loja até você aprovar. O menu mostra quantas estão esperando.

- **Aprovar** exibe na página do produto; **Rejeitar** esconde; **Excluir** remove a avaliação e as fotos dela.
- **Responder** escreve uma resposta pública abaixo da avaliação (visível depois de aprovada).
- Quando um cliente edita uma avaliação, ela volta para **Pendente**.
- Excluir ou anonimizar um cliente também exclui as avaliações e fotos dele.
- Desligar a configuração esconde todas as avaliações e impede novas. Suas avaliações aprovadas continuam salvas.
- A storefront incluída mostra as estrelas nos cards e nas páginas de produto, a lista de avaliações com fotos e a sua resposta, e o formulário de avaliação para clientes que compraram o produto. Nada disso aparece enquanto a configuração estiver desligada.
- O texto e as fotos dos clientes não são confiáveis. Olhe as fotos antes de aprovar.

### Devoluções e reembolsos {#returns-and-refunds}

O cliente pede a devolução pela página do pedido, ou você abre uma. Aprove ou rejeite, marque como
recebida e escolha se os itens voltam ao estoque. Depois registre o **reembolso**: `manual` quando
você mesmo envia o dinheiro, `gateway` quando o plugin de pagamento permite. Só administradores fazem reembolso.

## Clientes e privacidade {#customers-and-privacy}

Os clientes podem baixar seus dados e excluir a própria conta por conta própria. Os administradores podem fazer as duas coisas
por eles na página do cliente. A exclusão anonimiza os pedidos e os mantém para os registros fiscais. Não pode ser
desfeita.

## Login com Google {#sign-in-with-google}

Os clientes ganham um botão "Entrar com Google" na loja. É grátis e leva uns dez minutos. Você
precisa de uma conta Google e da loja já no ar no endereço definitivo, com HTTPS. Os nomes dos
menus no Google Cloud Console mudam de tempos em tempos.

### 1. Copie o URI de redirecionamento no seu Admin

Abra **Admin → Login social** e copie o **URI de redirecionamento autorizado**. Ele é assim:
`https://sua-loja.com.br/api/v1/storefront/auth/google/callback`. Se o domínio mostrado não for o
endereço público da loja, corrija antes a URL pública (veja o [guia de deploy](/DEPLOY_GUIDE)).

### 2. Crie um projeto no Google

Abra [console.cloud.google.com](https://console.cloud.google.com), abra o seletor de projetos no
topo e escolha **Novo projeto**. Dê o nome da sua loja e selecione o projeto depois de criado.

### 3. Preencha a tela de consentimento

Abra a [Google Auth Platform](https://console.cloud.google.com/auth/overview) e escolha
**Começar**:

1. Nome do app: o nome da sua loja. É o que o cliente lê na tela do Google.
2. E-mail para suporte do usuário: o seu e-mail.
3. Público-alvo: **Externo**.
4. E-mail de contato: o seu e-mail. Aceite a política do Google e crie.

Depois, em **Branding**, coloque a página inicial da loja, a política de privacidade e os termos de
uso, e o seu domínio em **Domínios autorizados**.

![Página Branding no Google com os campos de logotipo, página inicial, política de privacidade e termos de serviço](/google-login/branding.png)

O logotipo é opcional. Se você enviar um, o Google pede a verificação da marca antes de mostrá-lo
aos clientes. Para pular isso por enquanto, deixe o logotipo vazio.

A loja só pede ao Google o nome, o e-mail e o perfil básico do cliente. Nenhuma permissão sensível
é pedida.

### 4. Crie o cliente OAuth

Abra [APIs e serviços → Credenciais](https://console.cloud.google.com/apis/credentials) e escolha
**Criar credenciais → ID do cliente OAuth** (é o mesmo que **Clientes → Criar cliente** na Google
Auth Platform):

![Google Cloud Console, página Credenciais com o menu Criar credenciais aberto](/google-login/criar-credencial.png)

1. Tipo de aplicativo: **Aplicativo da Web**.
2. Nome: qualquer um, por exemplo `OxidStore`.
3. **URIs de redirecionamento autorizados → Adicionar URI**: cole o endereço do passo 1, exatamente
   como copiou.
4. **Origens JavaScript autorizadas** pode ficar vazio, ou levar o endereço da sua loja.
5. Crie. O Google mostra o **ID do cliente** e a **Chave secreta do cliente**. Copie a chave agora:
   o Google não mostra de novo. Se perder, abra o cliente e escolha **Add secret**.

No final, o cliente fica assim:

![Cliente OAuth de aplicativo da Web, com a origem, o URI de redirecionamento, o ID do cliente e a chave mascarada](/google-login/cliente-oauth.png)

### 5. Cole os dois no Admin

De volta em **Admin → Login social**, cole o ID do cliente e a chave secreta, marque **Ativar
"Entrar com Google"** e salve. O status tem que dizer que está ativo. A chave é salva criptografada
e nunca é mostrada de novo. Cole só aqui, nunca em chat, issue ou print.

### 6. Publique o app no Google

Enquanto o app estiver em **Teste**, só entram os e-mails listados em **Público-alvo → Usuários de
teste**. Adicione o seu para experimentar. Quando funcionar, escolha **Público-alvo → Publicar app**
para qualquer cliente poder entrar. O status tem que ficar **Em produção**. Se você enviou um logotipo, o Google também avisa que o app
precisa ser verificado; envie para análise quando quiser a sua marca na tela do Google.

![Página Público no Google com o status de publicação "Em produção" e o tipo de usuário "Externo"](/google-login/publicar-app.png)

### 7. Teste

Abra a loja em uma janela anônima, vá na tela de login e escolha **Entrar com Google**. Você deve
voltar para a loja já logado.

### Se der errado

| O que aparece | O que conferir |
|---|---|
| Nenhum botão do Google na loja | O status no Admin não está ativo: marque a opção, preencha os dois campos e salve. Uma vitrine própria também precisa implementar o botão (veja o [guia da storefront](/STOREFRONT_GUIDE)). |
| `Erro 400: redirect_uri_mismatch` | O endereço no Google é diferente do que está no Admin. Compare `https`, `www` e a barra no final. Mudanças no Google podem levar alguns minutos. |
| `Erro 403: access_denied` | O app ainda está em Teste e esse e-mail não é usuário de teste. Adicione o e-mail ou publique o app. |
| `Erro 401: invalid_client` | ID do cliente errado, ou o cliente foi apagado no Google. |
| Volta para a loja com `social_login_error=login_failed` | Quase sempre é a chave secreta errada: cole de novo. Se a vitrine está em outro domínio, esse domínio precisa estar em `CORS_ALLOW_ORIGINS`. |
| Volta para a loja com `social_login_error=email_not_verified` | O Google não verificou o e-mail dessa conta. O cliente pode entrar com o código por e-mail. |

Se o e-mail do Google pertencer a um cliente que já tem conta, as duas são unificadas, mas só
quando o Google confirma esse e-mail.

## Sua equipe {#your-team}

**Equipe** adiciona pessoas com e-mail e senha próprios. Não compartilhe uma conta.

| | Administrador | Operador |
| :--- | :--- | :--- |
| Catálogo, mídia, coleções, cupons | Sim | Sim |
| Pedidos, envios, devoluções, mensagens, clientes | Sim | Sim |
| Prévia de importações | Sim | Sim |
| Aplicar ou desfazer importações, reembolsos, exportação e exclusão de dados de clientes | Sim | Não |
| Plugins, tema, configurações da loja, páginas legais, e-mail, atualizações | Sim | Não |
| Tokens de IA, webhooks, log de auditoria, equipe | Sim | Não |

Os operadores ainda podem ver algumas dessas áreas pela API, mas não podem alterá-las. Dê à nova pessoa uma
senha inicial e peça que ela a troque em **Segurança e e-mail → Minha senha**. Bloquear
alguém ou mudar o papel ou a senha dessa pessoa a desconecta na hora.

Os tokens de IA não ficam presos à pessoa que os criou. Revise a lista em **IA / MCP** quando
alguém sair.

## Trabalhando com uma IA {#working-with-an-ai}

Crie um token por assistente, só com os escopos de que ele precisa, e revogue o que não usar mais.
Pedidos úteis:

- *"Confira meu catálogo e diga o que está faltando."*
- *"Aumente em 5% o preço de todas as canecas. Mostre a prévia antes."*
- *"Quais pedidos estão pagos e não foram enviados?"*
- *"Escreva rascunhos de resposta para as mensagens de clientes em aberto. Não envie antes de eu ler."*

O **Log de auditoria** mostra o que cada token alterou.

## Backups e atualizações {#backups-and-updates}

Faça backup do banco de dados, da pasta de storage e do `.env`, e teste uma restauração. Leia o changelog antes de
atualizar. Os comandos estão em [Atualizações e backups](./DEPLOY_GUIDE.md#_6-updating-backups).

## Quando algo dá errado {#when-something-goes-wrong}

| Problema | O que fazer |
| :--- | :--- |
| Nenhum código de acesso chega | Gere um no servidor: veja [Quando o e-mail está fora do ar](./DEPLOY_GUIDE.md#when-e-mail-is-down). |
| Esqueceu a senha | Use **Esqueci minha senha** na página de login. |
| Uma integração parou | Abra a página do plugin e leia os jobs recentes. |
| Um produto não aparece na loja | Confira se ele está ativo, e não como rascunho. |
