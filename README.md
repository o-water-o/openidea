<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="src-tauri/icons/source/openidea-wordmark-dark.svg">
    <img src="src-tauri/icons/source/openidea-wordmark.svg" alt="OpenIDEA" height="56">
  </picture>
</p>

<p align="center">
  An unofficial fork of <a href="https://github.com/l0ng-ai/openidea">OpenIDEA</a> optimised for Python development.
</p>

<p align="center">
  English · <a href="README.zh-CN.md">简体中文</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.az.md">Azərbaycanca</a> · <a href="README.ru.md">Русский</a> · <a href="README.ja.md">日本語</a> · <a href="README.ar.md">العربية</a>
</p>

Download the Linux, Windows or Intel Mac build from [Releases](https://github.com/o-water-o/pyidea/releases/latest). Install updates manually from the same page.

## Python improvements

- Get immediate suggestions for keywords and local names, even while the language server starts.
- Syntax checks wait for a pause in typing, reducing false alarms and flickering underlines.
- OpenIDEA uses **ty** by default for type checking, code completion and navigation.
- Install ty and Ruff once through OpenIDEA and share them across projects and virtual environments.

## Run from source

Install the [prerequisites](docs/en/contribute/setup.mdx#prerequisites), then run `pnpm install` followed by `pnpm tauri dev` from the root of this fork.

## License

[Apache 2.0](LICENSE). Bundled third-party assets are listed in [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md).

<sub>Not affiliated with JetBrains. IntelliJ IDEA is a trademark of JetBrains s.r.o.</sub>
