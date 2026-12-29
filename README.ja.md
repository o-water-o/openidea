<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="src-tauri/icons/source/openidea-wordmark-dark.svg">
    <img src="src-tauri/icons/source/openidea-wordmark.svg" alt="OpenIDEA" height="56">
  </picture>
</p>

<p align="center">
  Python 開発に特化した <a href="https://github.com/l0ng-ai/openidea">OpenIDEA</a> の非公式フォークです。
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.az.md">Azərbaycanca</a> · <a href="README.ru.md">Русский</a> · 日本語 · <a href="README.ar.md">العربية</a>
</p>

Linux、Windows、Intel Mac 用のインストーラーは [Releases](https://github.com/o-water-o/pyidea/releases/latest) から入手できます。更新時も同じページから手動でインストールしてください。

## 主な改善点

- 言語サーバーの応答を待たずに、キーワードやローカル変数名の補完候補をすぐに表示します。
- 入力が一段落してから構文をチェックし、入力途中の誤検出や赤い波線のちらつきを抑えます。
- 型チェック、コード補完、定義へのジャンプには標準で **ty** を使用します。
- ty と Ruff は OpenIDEA から一度インストールすれば、複数のプロジェクトや仮想環境で共有できます。

## ソースから実行

[必要なツール](docs/en/contribute/setup.mdx#prerequisites)をインストールし、このリポジトリのルートで `pnpm install`、`pnpm tauri dev` の順に実行します。

## ライセンス

[Apache 2.0](LICENSE)。同梱されているサードパーティ製アセットは [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md) に記載されています。

<sub>JetBrains とは関係ありません。IntelliJ IDEA は JetBrains s.r.o. の商標です。</sub>
