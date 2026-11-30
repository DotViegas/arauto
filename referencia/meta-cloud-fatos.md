# Facts read on Meta's WhatsApp Cloud API

**Status: facts read, none tried.** What Arauto assumes about Meta's WhatsApp Cloud API, the service behind the official engine ([decision 0057](../docs/decisoes/0057-a-api-oficial-do-whatsapp-como-segundo-motor.md), proposal), with the origin of each statement.

**Read on 28/11/2026, in Meta's developer documentation and on Meta's own screens; the latest Graph API version then was v27.0.** The rows added on 29/11/2026 (marked in their text) come from the Arquiteto's reading of Meta's media documentation for the second part, and from Meta's error page as read on 28/11/2026. **Nothing was tried against a real account**: no call was made with a real key, no number was added, no app was created. Other dates, other Graph versions and other languages of Meta's screens were not read. Meta changes its screens, labels and API: a changed label is a one-line change in the table of section 9, and a fact that turns false is corrected here with its new date.

Marking: **[doc]** read in Meta's public documentation (the English page read signed out; where a sentence comes from the Portuguese page it is Meta's own machine translation of the same page, which Meta warns may differ from the screen). **[screen]** seen on Meta's current screen, read-only, in Portuguese (Brazil). **[wizard]** seen in the create-app wizard, which was opened and cancelled before its last button; nothing was created. **[code]** what the hub does, read in the build of 28/11/2026 (a statement about Arauto, not about Meta). **[to check]** nobody saw it yet.

Documentation base: `https://developers.facebook.com/documentation/business-messaging/whatsapp/`. Meta moved its documentation there; the older `/docs/whatsapp/...` addresses redirect.

## 1. The API and its versions

| Fact | Origin |
|---|---|
| The latest Graph API version is v27.0, introduced on 04/11/2026 (the changelog index). The page that lists versions still showed v26.0. One sample in the documentation still used v23.0. | [doc] |
| The hub uses one version, a constant of the build (`v27.0`); a new version needs a contract test against the real API, which does not exist yet. | [code] |

## 2. The account model

| Fact | Origin |
|---|---|
| Since Meta's "account model evolution" (rollout from 23/09/2026) the old WhatsApp Business Account is split into a **WhatsApp account** (holds one phone number) and a **Messaging account** (templates, billing, webhooks). "Existing WABA IDs remain the same and denote Messaging account IDs." | [doc] |
| `message_templates` and `subscribed_apps` (and the webhook subscription) take the Messaging account ID. `phone_numbers` reads "the numbers associated with your Messaging account": the same ID (inferred). | [doc]; the second part [to check] |
| The WhatsApp account has its own ID only from a later phase (announced for the first half of 2027), with no endpoints yet. The hub stores only the Messaging account ID and the phone number ID. | [doc], [code] |
| The screens already show "Contas do WhatsApp" and "Contas de mensagens", and the API Setup panel says "conta de mensagens". The guide therefore labels the field "Messaging account ID (formerly WhatsApp Business Account ID)". | [screen] |
| The screens call the company's account at Meta a "business portfolio" [portfólio empresarial]; its ID is shown under the portfolio's name. | [screen] |

## 3. Keys, permissions and app mode

| Fact | Origin |
|---|---|
| The key the hub needs belongs to a **system user** of the company's portfolio, with expiry "never". The temporary key of the API Setup panel expires quickly and a new one is made on every visit. | [doc] |
| A system user needs access to **both** the WhatsApp account and the Messaging account: "Access to the Messaging account alone is not sufficient"; Business Suite does not cascade one to the other. The screen groups assets as Apps, **WhatsApp accounts** and **Messaging accounts** (English group names on the Portuguese screen). | [doc]; the groups [screen] |
| Permissions: `whatsapp_business_messaging` sends and receives messages and status webhooks; `whatsapp_business_management` reads the account, phone numbers, templates and other webhooks; `business_management` is "only needed if you need to programmatically access your business portfolio ... rarely needed". The hub requires the first two and accepts the third with a "not needed" sentence. | [doc], [code] |
| For use of the API by the company itself ("Direct Developer"), "you do not need Advanced access or app review". | [doc] |
| The create-app wizard lists **App Review** among its publishing requirements ("Exigido para 1 caso de uso"). This does not agree with the previous row and has not been settled. | [wizard]; [to check] |
| "Make sure your app is in Live mode; some webhooks will not be sent if your app is in Dev mode." Live mode is no longer a switch: it is the **Publish** page of the app (`/apps/{app}/go_live/`), with "Publicar" for an unpublished app and "Tirar do ar" for a published one; the app card in My Apps shows "Modo: Ativo" (the other value, "Em desenvolvimento", has not been seen). The privacy policy URL and the category are fields of App settings → Basic. What the Publish button asks for was not seen. | [doc]; the pages [screen] (buttons not clicked) |
| The hub cannot read the app mode reliably: the step is ticked by the admin, and the first real message is the proof. | [code] |

## 4. Calls the hub makes, and what Meta documents about them

| Call | What was read | Origin |
|---|---|---|
| `GET /debug_token?input_token=...` with an app access key (`{app id}\|{app secret}`) or a developer user key | `data`: `app_id`, `application`, `expires_at`, `data_access_expires_at`, `is_valid`, `issued_at`, `metadata`, `profile_id`, `scopes`, `granular_scopes` (scope and `target_ids`; targets omitted when the permission applies to all), `user_id`. `type` is not in the field table; `expires_at` of a key that never expires is not stated; the error for a wrong app secret is not stated. | [doc] |
| The same call, as built | The key travels as `input_token` in the query (Meta's documented form) and the app access key in `Authorization: Bearer` (the form is to be confirmed by a contract test); the hub treats an absent `expires_at` as "Meta did not say" and `0` as permanent. | [code]; [to check] |
| `GET /{messaging account}` | Readable fields include `name`, `business_verification_status` (`expired`, `failed`, `ineligible`, `not_verified`, `pending`, `pending_need_more_info`, `pending_submission`, `rejected`, `revoked`, `verified`), `health_status`, `whatsapp_business_manager_messaging_limit` and `on_behalf_of_business_info`. `owner_business_info` and `account_review_status` are **not listed**. | [doc] |
| `GET /{messaging account}?fields=owner_business_info` | The hub uses it to check that the portfolio typed owns the account. If Meta answers "unknown field" (code 100) after the account itself was read, the step is "not shown by Meta" and may be ticked. | [code]; [to check] |
| `/{messaging account}/phone_numbers` | The reference documents `POST` only. The phone number node page answered 404 when read, so the hub reads only `id`, `display_phone_number`, `verified_name` and, separately, `name_status`. | [doc], [code] |
| `/{messaging account}/subscribed_apps` | `GET` is documented (`data` of WhatsAppApplication). `POST` is **not documented** on that reference page; the hub uses it for "Subscribe the app" and the contract test must confirm it. | [doc]; [to check] |
| `/{app}/subscriptions` | "WhatsApp webhooks are not supported here; configure them in the App Dashboard." The hub does not use it. | [doc] |
| `GET /{media id}` (added 29/11/2026) | Meta serves a received file in two calls: this one, on the Graph host, answers `url`, `mime_type`, `sha256` and `file_size`; the `url` is on Meta's media host and is fetched with the same key in `Authorization`. The encoding of `sha256` is not stated (the hub accepts hex and base64), and the `url` is valid about 5 minutes. | read in the documentation by the Arquiteto, 29/11/2026; [to check] |
| The media host (added 29/11/2026) | `lookaside.fbsbx.com`, `https` on 443, path `/whatsapp_business/attachments/`. The hub fetches the file only when the `url` is exactly that form and refuses anything else before a connection; a changed host at Meta fails closed and is a one-line change after a new dated fact here. | [to check] (from Meta's documentation; never seen on an account); [code] for what the hub accepts |
| Sending, upload, register (added 29/11/2026) | The hub sends text, image, document, audio, template (header image and positional or named variables) and reaction through the number's `messages` edge, uploads files and header images by `media` (a media id lasts 30 days), asks `request_code` and `verify_code` for the number's verification code, and `register` with a 6-digit PIN. None of these calls was made on a real account. | [code]; Meta's side [to check] |

## 5. The webhook

| Fact | Origin |
|---|---|
| Verification: `GET` with `hub.mode=subscribe`, `hub.verify_token` and `hub.challenge`; the endpoint echoes the challenge. Meta's pages do not say in which order the parameters come, nor that no others come. | [doc] |
| The challenge (added 30/11/2026) | Meta's two pages disagree on its type. The WhatsApp "create webhook endpoint" page calls `hub.challenge` a random string that Meta generates (example `1158201444`); the Graph API "Getting started" webhooks page calls it an int. The hub therefore treats it as an opaque string. | [doc] |
| What the hub accepts and refuses on the verification request (added 30/11/2026) | Accepted: the three parameters in any order; names and values percent-decoded (`+` stays a plus); a few more parameters of Meta's, read past and never used (up to 8, each name up to 64 bytes and value up to 512 bytes, query up to 2048 bytes); empty pieces; the address with or without one closing slash. The challenge is echoed as Meta sent it, decoded: printable ASCII, 1 to 256 bytes. Refused with the empty 404: any parameter of the three twice or missing, a mode other than `subscribe`, a verify value that is not the one drawn last for that engine and within its 15 minutes, a challenge empty, too long, with a space, a control byte or a byte that is not ASCII, a broken percent sequence, bytes that are not text, too many or too long extra parameters, a path with a second closing slash or anything after the handle. The log says which part was refused with a fixed word only (`verification mode`, `verification token`, `verification challenge`, `verification unknown parameter`, `verification encoding`) and, for a path under the webhook prefix that is not a handle, `path`; never a value. | [code], build of 30/11/2026, covered by unit tests; not tried against Meta |
| The first live verification (added 30/11/2026) | The first live verification of an address by Meta was refused by the hub **before this change**, which accepted only the three parameters, each once, with a challenge of letters, digits, `-` and `_` up to 64 bytes. The log of that day did not show which part of Meta's request differed, so the exact difference is **not known**; the change above widens what is accepted (and names the refused part in the log) from Meta's pages, not from a seen request. Whether Meta's verification now passes is [to check] until it is tried on a real account. | [observed], mission 7; the cause [to check] |
| Delivery: `POST` with the header `X-Hub-Signature-256: sha256={signature}`, the HMAC-SHA-256 of the payload with the **app secret**. The signature carries no time. Payloads up to 3 MB. | [doc] |
| Meta retries a call that does not answer 200 for up to 7 days (the generic webhooks page says 36 hours); duplicates are possible. | [doc] |
| Inbound messages and delivery statuses arrive **only** by webhook: there is no history API, no chat list and no contact check. | [doc] |
| Meta's address ranges change; mutual TLS with a Meta client certificate is offered. The hub relies on neither. | [doc], [code] |
| The dashboard's "Test" button sends a sample for a field; whether its timestamp can be old is not known. The hub answers 200 to a signed event older than 7 days and keeps only the proof that a signed event arrived. | [to check]; [code] |

## 6. Errors

| Fact | Origin |
|---|---|
| The error object has `message`, `type`, `code`, `error_subcode`, `error_user_title`, `error_user_msg` and `fbtrace_id`. Code 190 has subcodes 458, 459, 460, 463 (expired), 464, 467 and 492. The hub keeps only the HTTP status, the code and the subcode, never Meta's text. | [doc], [code] |
| Most send failures are asynchronous: the send answers a message id and the failure arrives later in a status webhook; 130429 (throughput) and 190 are synchronous. | [doc] |
| Error 2388103 belongs to Meta's phone number migration API; its newer text reads "Phone number migration isn't supported for accounts on the new WhatsApp account model". Arauto does not use that API. The direct path (delete the account in the phone app, add the number in WhatsApp Manager, verify, register) has no statement that it changed. | [doc] |
| After the phone-app account is deleted Meta says to wait "up to 3 minutes"; error 133015 says to wait 5 minutes. The guide waits 5. | [doc] |
| The code Meta gives for a test message to a phone outside the test recipient list was not found on the current error page (older documentation: 131030, "Recipient phone number not in allowed list"). The label of the test recipient list manager was not found either. | [to check] |

## 7. Numbers, names and limits (for the second part)

| Fact | Origin |
|---|---|
| Registering a number is only by API (`POST /{phone number}/register` with a 6-digit PIN); adding the number and verifying ownership happens in WhatsApp Manager ("Adicionar telefone"). The PIN is being phased out for eligible numbers (the "Two-step verification" tab disappears). | [doc] |
| A display name is checked automatically when the number reaches a higher messaging limit (`phone_number_name_update` webhook). After a name approval the number must be registered again for the name to take effect. Whether a number can send while the name is pending is not stated. | [doc]; [to check] |
| The messaging limit is per business portfolio: unique users outside the 24-hour window in a moving 24 hours (tiers 250, 2,000, 10,000, 100,000, unlimited); field `whatsapp_business_manager_messaging_limit` (`messaging_limit_tier` is deprecated). Quality rating: GREEN, YELLOW, RED, NA. Default throughput 80 messages a second per number. | [doc] |
| Outside the 24-hour customer-service window only an approved template can be sent. Templates are read with `GET /{messaging account}/message_templates`; statuses include APPROVED, PENDING, REJECTED, PAUSED and DISABLED; categories MARKETING, UTILITY and AUTHENTICATION; `parameter_format` is positional or named. | [doc] |
| When a user has adopted a username, `wa_id` and `from` may be absent; the phone is present if the business messaged that number in the last 30 days. | [doc] |
| Media: an upload gives an id valid 30 days; inbound media ids last 7 days; the download address lasts 5 minutes and needs the key; images up to 5 MB (JPEG, PNG). | [doc] |

## 8. What the hub does with Meta's answers (for the record)

Fact, code of 28/11/2026 and 29/11/2026, covered by tests against a fake Meta (`crates/arauto-testkit`), not against Meta: every answer is reduced to (status, code, subcode) and mapped to a fixed sentence; an unknown combination gives "Meta refused it (code N)"; the key is never in a log (a test with planted values checks it); `expires_at` absent is not taken as permanent; a changed id or secret deletes what was observed with the old value.

### Meta's codes and the hub's table (added 29/11/2026)

The hub reduces every Meta answer to its code and maps it with one closed table; Meta's text never goes further. The meaning of a code is Meta's, read on its error page on 28/11/2026 where the column says [doc]; where it says [code only] the code is in the hub's table and its meaning was not recorded here. A refusal that sets a state also raises an alert ([10](../docs/10-maquinas-de-estado.md), section 9).

| Meta code | Meaning | Origin | Hub answer |
|---|---|---|---|
| 131047 | Free text outside the 24-hour window | [doc] | AR-717 |
| 132001, 132007, 132015, 132016 | Template missing or wrong language or not approved; policy; paused; disabled | [doc] | AR-718 |
| 131050 | The person stopped marketing messages from the number | [doc] | AR-719 |
| 131049 | WhatsApp held a marketing message to limit them per person | [doc] | AR-720 |
| 131026, 131021 | Undeliverable (131021 [code only]) | [doc]; [code only] | AR-721 |
| 131030 | Recipient not on the test number's list (older documentation; not on the current error page) | [to check] | AR-721 |
| 131048, 368, 131031 | Number restricted for quality; policy (131031 [code only]) | [doc]; [code only] | AR-722, state restricted |
| 190, 200, 10 | Key expired or refused; permission | [doc] | AR-702, state keys refused |
| 131042 | Payment problem of the account | [doc] | AR-702, state payment problem |
| 133010 | Number not registered | [doc] | AR-702, state not registered |
| 130429, 131056, 80007, 4 | Speed of the number; speed to one person (80007 and 4 [code only]) | [doc]; [code only] | AR-704 with a wait |
| 132000, 132012 | Wrong template values | [doc] | AR-711 |
| 100, 131008, 131009, 132005, 131051 | An argument Meta refused | [code only] | AR-711 |
| 131000 | Unknown failure | [doc] | AR-703 |
| 131005, 131045 and any other code | Permission, certificate, or not known | [code only] | AR-703 |
| (no answer) | A timeout or a failed connection after the request may have left | [code] | AR-713 (the result is unknown) |

## 9. Meta's screens, walked on 28/11/2026

Walked read-only, in a browser session that already existed, with Meta's interface in Portuguese (Brazil). Labels are given as the English name, then Meta's Portuguese label in brackets as the screen showed it. "Mission" is the number in the panel's guide ([07](../docs/07-telas.md), T10), matched by the content of each row. No identifier, name, phone number or business data is recorded here. Several labels are English even on the Portuguese screen ("Payment method", "Messaging accounts", "Employee"); the guide shows them as Meta shows them.

| Mission | Site and path | Click path | Field or value | Where on the screen | Mark |
|---|---|---|---|---|---|
| 1 | `business.facebook.com` `/latest/settings/business_info` | Settings [Configurações] → Business info [Informações da empresa] | Business portfolio ID [Identificação do portfólio empresarial] | under the portfolio's name, top of the portfolio information | [screen] |
| 12 | same | Settings → Authorizations and verifications [Autorizações e verificações]; also on Business info | Business verification status [Status de verificação da empresa]: Verified [Verificada] | Business info, below the company details | [screen] |
| 2 | `developers.facebook.com` `/apps/` | My Apps [Meus apps] → Create app [Criar aplicativo] | App ID [Identificação do aplicativo], on each app's card | under the app's name | [screen] |
| 2 | `/apps/creation/`, step 1 | Create an app [Criar um app]; the steps on top: App details · Use cases · Business · Requirements · Overview [Detalhes do app · Casos de uso · Empresa · Requisitos · Visão geral] | App name [Nome do app] (0/30), App contact email [Email de contato do app]; Cancel · Next [Cancelar · Avançar] | | [wizard] |
| 2 | same, step 2 | Add use cases [Adicionar casos de uso]; filter Business Messaging | Connect with customers through WhatsApp [Conectar-se com clientes pelo WhatsApp] | under "Em destaque" and "Business Messaging" | [wizard] |
| 2 | same, step 3 | "Which business portfolio do you want to connect to this app?" | the portfolio choice, with "Verificação da empresa concluída" | list "Businesses" | [wizard] |
| 2 | same, step 4 | Publishing requirements [Requisitos de publicação] | lists business verification and **App Review [Análise do App]**, "Exigido para 1 caso de uso" | | [wizard] |
| 2 | same, step 5 | Overview [Visão geral] → Create app [Criar aplicativo] (**not clicked**) | | last step | [wizard] |
| 2, 5 | `/apps/{app}/settings/basic/` | App settings [Configurações do app] → Basic [Básico] | App ID [ID do Aplicativo]; App secret [Chave Secreta do Aplicativo] with Show [Mostrar] (asks for the Facebook password: [doc]) | top of the Basic page | [screen] (Show not clicked) |
| 3 | the app's dashboard | Use cases → Customize → Connect on WhatsApp → Quickstart [Personalizar caso de uso → Conectar no WhatsApp → Início rápido]; Start using the API [Começar a usar a API] | | left menu "Casos de uso" | [doc] |
| 3 | the app's dashboard | Use cases → Customize → API Setup [Casos de uso → Personalizar → Configuração da API] | Messaging account [conta de mensagens] drop-down; Messaging account ID [identificação da conta de mensagens]; From [De] (the test number); Phone number ID [identificação do número de telefone]; Generate access token [Gerar token de acesso] (a temporary key) | the API Setup panel | [doc] |
| 4, 6 | `business.facebook.com` `/latest/settings/system_users` | Settings → System users [Usuários do sistema] → Add [Adicionar] | name and role Admin or Employee | list on the left; Add on the top right | [screen] |
| 4 | same, a system user selected | Assigned assets [Ativos atribuídos] · Installed apps [Apps instalados]; Assign assets [Atribuir ativos] → the app: Manage app / Full control [Gerenciar app / Controle total]; WhatsApp: Manage WhatsApp Business accounts / Full control | asset groups: Apps, **WhatsApp accounts**, **Messaging accounts** | panel on the right | [screen] (groups); [doc] (the assign dialog) |
| 4 | same | Generate token [Gerar token] → choose the app, token expiration (never), permissions → Generate token; also Revoke tokens [Anular tokens] | permissions: `business_management`, `whatsapp_business_management`, `whatsapp_business_messaging` | system user panel | [screen] (buttons, not clicked); [doc] (the dialog) |
| 7 | the app's dashboard | Use cases → Customize → Configuration [Configuração] | Callback URL [URL de retorno de chamada]; Verify token [Verificar token]; then the list of fields → subscribe to `messages`; per field Test [Testar] | the Configuration panel | [doc] (Portuguese by Meta's translation); "Testar" [to check] |
| 8 | API Setup | To [Para]: add or manage the list of recipient phones | the label of the list manager | API Setup | [to check] |
| 9 | `business.facebook.com` `/latest/settings/whatsapp_account` (lists the Messaging accounts) | Settings → WhatsApp accounts / Messaging accounts → the account → Payment method · Payment settings [Configurações de pagamento] | Payment method (English on the Portuguese screen) | the account's detail panel, Summary | [screen] |
| 9 | WhatsApp Manager [Gerenciador do WhatsApp] | Payment settings [Configurações de pagamento] | | left menu | [screen] (menu only) |
| 10 | `/apps/{app}/settings/basic/` | App settings → Basic | Privacy Policy URL [URL da Política de Privacidade]; Category [Categoria]; then Save changes [Salvar alterações] (not clicked) | middle of the Basic page | [screen] |
| 10 | `/apps/{app}/go_live/` | left menu Publish [Publicar] → page "Publicar" | for a published app the button is Unpublish [Tirar do ar]; for an unpublished app Publish [Publicar] (not seen); badge "Publicado" in the left menu | the Publish page | [screen] (a published app; buttons not clicked) |
| 10 | `/apps/` | My Apps → the app's card | Mode: Live [Modo: Ativo] | the app's card | [screen] |
| 11, 16 | `business.facebook.com` `/latest/whatsapp_manager/phone_numbers/` | WhatsApp Manager → Account tools → Phone numbers [Ferramentas da conta → Números de telefone] → Add phone number [Adicionar telefone] | columns Phone number · Name · Status · Quality rating [Número de telefone · Nome · Status · Classificação de qualidade]; "Selecione uma conta do WhatsApp Business" on top | the list page | [screen] (Add not clicked) |
| 11 | same → a number | Profile [Perfil] → Display name [Nome de exibição] → Edit [Editar] | | the number's detail | [doc] |
| 12 | WhatsApp Manager | Account tools → Messaging limits [Limites de mensagens] | | left menu | [screen] (menu) |
| 13 | WhatsApp Manager | Message templates → Manage templates [Modelos de mensagens → Gerenciar modelos] | | left menu | [screen] (menu) |
| 15 | the WhatsApp app on the phone | Settings → Account → Delete my account [Configurações → Conta → Excluir minha conta] | | phone | [doc] (the app may say "Apagar conta": [to check] on the phone) |
| 17 | (API) | register needs a 6-digit PIN | | | [doc] |

Not found on the screens: the label of the test recipient list manager, and the error code for a test message to a phone outside that list.
