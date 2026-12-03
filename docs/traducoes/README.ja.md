<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../marca/arauto-ia-escuro.svg">
    <img src="../marca/arauto-ia-claro.svg" alt="Arauto[IA]" width="440">
  </picture>
</p>

<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.hi.md">हिन्दी</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <b>日本語</b>
</p>

<p align="center">
  <b>たくさんの Hermes エージェントがひとつのチームとして働き、<br>
  それぞれが届くべきところにだけ届きます。</b><br>
  エージェントをつなぎ、誰が誰と話せるかを決め、<br>
  それぞれに WhatsApp 番号へのアクセスを与える hub です。
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../marca/selos-ja-escuro.svg">
    <img src="../marca/selos-ja-claro.svg" alt="無料。Apache-2.0 ライセンス。Rust 製。最初の MVP を開発中。" width="392">
  </picture>
</p>

<p align="center">
  <a href="../01-visao.md">ビジョン</a> ·
  <a href="../02-como-funciona.md">仕組み</a> ·
  <a href="../04-seguranca-conexao.md">接続のセキュリティ</a> ·
  <a href="../15-mvp.md">最初の MVP</a> ·
  <a href="../glossario.md">用語集</a>
</p>

<p align="center">
  <img src="../marca/capa.webp" alt="丘の上で夕日を眺める Arauto のマスコットの後ろ姿" width="100%">
</p>

> **状態：最初の MVP を開発中。** 設計はこれらのドキュメントにあります。コードは書き始めたばかりで、まだ利用できるバージョンはありません（[docs/15-mvp.md](../15-mvp.md)）。このプロジェクトは無料で、コードは Apache-2.0 ライセンスで公開されています（[決定 0015](../decisoes/0015-licenca.md)）。

Hermes Agent は Nous Research の AI エージェントです。Arauto は独立したプロジェクトであり、Hermes Agent の作者とも WhatsApp とも関係はありません。

このページからリンクしているドキュメントは英語で書かれています。

## なぜ Arauto なのか

会社全体をひとつのエージェントに任せると、そのエージェントはすべてを知っていて、
誰にでも何でも話してしまうかもしれません。
言語モデルに秘密を守らせるのは危ういことです。
遅かれ早かれ、ある部署の文脈が別の部署への回答に紛れ込みます。

Arauto は逆の側から始めます。**エージェントが届かないものは、漏らすこともできません。**

- **部署ごとに Hermes をひとつ、アクセスもそれぞれに。** 請求を担当するエージェントは、
  問い合わせの相手に応対するエージェントが持っているものを持ちません。
  それぞれが自分の仕事に合わせて設定されます。
- **それぞれの Hermes は、自分の仕事に属することだけを保持します。**
  コンテキストはまるごと自分の役割のために使え、
  ほかの部署の案件と場所を分け合いません。
- **あなたが許した範囲で、互いに話します。** ある Hermes は hub を通じて別の Hermes にメッセージを送ります。
  あなたが作ったリンクの上だけで、あなたが決めた向きにだけ送れます。
  受け取った側が何をするかを判断し、必要なことだけを共有します。
- **ひとつのチャネルで、権利は別々。** ある Hermes は WhatsApp の番号で応対し、
  別の Hermes は同じ会話を監査のために読むだけで、返信はできません。
- **Hermes のセッションを複数に。同じ Hermes に、
  命令を出すための番号をもう 1 つ追加します。**
  現在、Hermes 自身の WhatsApp Web チャネルが結びつけられる番号は 1 つだけです。
  Arauto を使うと、その Hermes に WhatsApp で話すための追加のセッションを 1 つ以上作れます。
  コマンドチャネルに加えて、WhatsApp の番号（命令専用、または一般向け対応も兼ねるもの）を
  Hermes に結びつけ、命令を出せる電話番号を指定します。一覧の人はそれぞれ自分専用の会話で、
  同時に Hermes と話すことができ、Hermes は同じ記憶を保ちます。
- **人は大事な場所に残ります。** めざすのは、デジタルの仕事をエージェントが担い、
  明確な指針のもとで、重要なことは人が決める会社です。

WhatsApp は最初のチャネルであって、目的ではありません。目的は、
どのエージェントもすべてを握らずに、一緒に働くエージェントたちです。

### これからのこと

まだ作られておらず、細部まで設計されてもいません。今あるものは
[最初の MVP](../15-mvp.md) にあります。

- **会社の中に、Hermes それぞれの居場所を。** 下から上がってきた依頼は、上の Hermes がリスクと承認の面から判断します。
  上から来た指示は、指示として認識されます。
  今のところ、メッセージに権限はなく、ただの情報です。
- **返事のある依頼。** そして、エージェントだけでは決められないときに、途中で承認する人。
- **仕事はひとつのチャネルから渡されます。** 指揮をとる人は ひとりの Hermes と話し、
  その Hermes がほかの Hermes に仕事を渡します。
- **WhatsApp のほかのチャネル。**

## ひと目でわかる

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../marca/em-uma-tela-ja-escuro.svg">
    <img src="../marca/em-uma-tela-ja-claro.svg" width="688" alt="3 つのステップ。1：パネルで「Hermes を接続」を選び、短いメッセージをコピーして Hermes のコマンドチャネルに送ります。2：Hermes がコネクタをインストールして確認コードを返すので、それをパネルに入力します。3：アクセスを設定すると、許可した番号で Hermes が読み取りと操作を始めます。">
  </picture>
</p>

- **接続はコピーして送るだけ。** エージェントに短いメッセージをひとつ送れば、確認コードが返ってきます。
  1 回限りの招待で、有効期間は 15 分です。
  （14/11/2026 に、実際の Hermes 2 台（Linux と Windows が 1 台ずつ）で試しました。コマンドブロックは代替として残ります。）
- **長く使われる秘密はチャットを通りません。** 認証情報は 2 台のマシンが作成し、接続のたびに入れ替わります。
- **会話はあなたの hub に保管されます。** Hermes は求められたときに参照するだけで、すべてに返信する必要はありません。
- **番号ごと、会話ごとに、あなたが決めます。** 各 Hermes にできること：読む、送る、変更する、起こされる。
- **それぞれが自分の環境にインストールします。** hub、エンジン、会話はあなたのサーバーに置かれます。

## 使う前に知っておくこと

- hub の公開番号を通じて届くものは**情報であり、命令ではありません**。命令は Hermes 自身のコマンドチャネルで行います（[ビジョン](../01-visao.md)、「Two WhatsApps, two roles」）。唯一の例外は、あなたが命令を受けるように設定した番号です（命令のみ、または一般向け対応との兼用）。その一覧にある電話番号が 1 つの Hermes に命令を出します。命令のみの設定では、ほかの人は命令を出せず、返信もありません。兼用の設定では、ほかの人は一般の人として対応されます（[決定 0058](../decisoes/0058-numeros-que-recebem-ordens.md)、提案：命令専用の番号は実際の Hermes で試しました。兼用は模擬エンジンに対してのみテストしました）。
- ある Hermes が WhatsApp で命令を受け取るチャットには、あなたがそのチャットをパネルまたはコマンドで登録したあと、hub はどの Hermes にも書き込みを許しません。守られるのは登録したものだけです（[決定 0051](../decisoes/0051-quem-da-ordens-a-um-hermes-no-whatsapp.md)、提案：実装済みで、模擬エンジンに対してテスト済み）。
- WhatsApp エンジンは**非公式クライアント**です。WhatsApp が番号をブロックすることがあります。失ってもかまわない番号を使ってください。
- セキュリティには既知の限界があり、[SECURITY.md](../../SECURITY.md) と [docs/05-modelo-de-ameacas.md](../05-modelo-de-ameacas.md) に書かれています。
- 設計はまだ実証されていません。記述の一部は[フェーズ 1](../12-roteiro.md) のテストにかかっています。

## エンジンについて

Arauto は単独では WhatsApp と通信しません。サードパーティのプログラムであるエンジンを操作します。設計は WAHA で確認しました（[確認した内容](../../referencia/waha-fatos.md)）。

Arauto はエンジンを**組み込みません**。エンジンは第三者のプログラムのままです。エンジンの費用とライセンスは、あなたとその作者との間の問題です。インストールする前に確認してください。

自分のエンジンを用意するか、作者の元のイメージをバージョン固定で、hub の隣の独立したサービスとして持ち込むレシピを使います（[決定 0052](../decisoes/0052-a-instalacao-traz-o-motor.md)、提案。現在そのようなレシピは [Easypanel](../../deploy/easypanel/README.md) 用の 1 つで、Easypanel 上ではまだ試していません）。

## 構成要素

| 要素 | 役割 |
|---|---|
| **Hub** | サーバー：パネル、コネクタの入口、会話のアーカイブ。エンジンを操作します。 |
| **コネクタ** | Hermes の隣で動く小さなプログラム。Hermes から見ると、ローカルのツールサーバーです。 |
| **エンジン** | WhatsApp と通信するプログラム。第三者のものです。自分で用意するか、インストールが独立したサービスとして持ち込みます。 |

## ドキュメント

| 知りたいこと | 読むもの |
|---|---|
| インストール方法 | [deploy/](../../deploy/README.md) |
| 何であり、何でないか | [docs/01-visao.md](../01-visao.md) |
| 利用者がたどる流れ | [docs/02-como-funciona.md](../02-como-funciona.md) |
| 構成要素と境界 | [docs/03-arquitetura.md](../03-arquitetura.md) |
| Hermes が参加し、戻り、離れる方法 | [docs/04-seguranca-conexao.md](../04-seguranca-conexao.md) |
| 起こりうる問題 | [docs/05-modelo-de-ameacas.md](../05-modelo-de-ameacas.md) |
| テーブル | [docs/06-modelo-de-dados.md](../06-modelo-de-dados.md) |
| 画面 | [docs/07-telas.md](../07-telas.md) |
| 各 Hermes にできること | [docs/08-permissoes.md](../08-permissoes.md) |
| Hermes から見えるツール | [docs/09-contrato-mcp.md](../09-contrato-mcp.md) |
| 状態と期限 | [docs/10-maquinas-de-estado.md](../10-maquinas-de-estado.md) |
| コネクタ | [docs/11-conector.md](../11-conector.md) |
| 構築の順序 | [docs/12-roteiro.md](../12-roteiro.md) |
| Hermes 同士の会話の方法 | [docs/13-conversa-entre-hermes.md](../13-conversa-entre-hermes.md) |
| コネクタと hub の間を流れるもの | [docs/14-protocolo-do-canal.md](../14-protocolo-do-canal.md) |
| 最初の MVP：含まれるものと実行方法 | [docs/15-mvp.md](../15-mvp.md) |
| それぞれの名前 | [docs/glossario.md](../glossario.md) |
| それぞれの選択の理由 | [docs/decisoes/](../decisoes/) |
| Hermes とエンジンで確認したこと | [referencia/](../../referencia/) |

まずビジョンと「仕組み」から読んでください。用語は用語集で説明しています。

## ドキュメントの読み方

各ドキュメントは 1 行目で自分の状態を示します：**計画**（*planejamento*）または**提案** （*proposta*）。本文では：

- **事実**（*fato*）は、バージョンと日付を添えて確認済みのもの。
- **提案**（*proposta*）は、まだ実証されていない設計。
- **保留中の決定**（*decisão pendente*）は、これから選ぶ必要があるもの。

決定には 3 つの状態があります：決定済み、提案中、保留中。

## ライセンス、脆弱性の報告、メンテナー

- **ライセンス：** Apache-2.0（[LICENSE](../../LICENSE)、[決定 0015](../decisoes/0015-licenca.md)）。
- **脆弱性の報告：** リポジトリの公開後、GitHub の非公開報告機能で受け付けます（[SECURITY.md](../../SECURITY.md)）。
- **メンテナーと貢献の方法：** リポジトリを一般公開する前に決めます。

## プロジェクトを支援する

<p align="center">
  <img src="../marca/cafe.webp" alt="コーヒーカップを持ち、カフェの入口で手を振る Arauto のマスコット。隣の黒板には buy me coffee と書かれている" width="600">
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../marca/em-breve-ja-escuro.svg">
    <img src="../marca/em-breve-ja-claro.svg" alt="近日公開" width="103">
  </picture>
</p>

<p align="center">
  Buy Me a Coffee のページを準備中です。<br>
  Arauto は無料です。コーヒーは感謝を伝える手段であり、対価ではありません。
</p>

<p align="center">
  <img src="../marca/mascote-pixel-acenando.svg" alt="手を振る Arauto のピクセルマスコット" width="108">
</p>

<p align="center"><sub>「Arauto」はポルトガル語で伝令のこと。メッセージを運び、告げる者です。</sub></p>
