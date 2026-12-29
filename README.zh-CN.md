<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="src-tauri/icons/source/openidea-wordmark-dark.svg">
    <img src="src-tauri/icons/source/openidea-wordmark.svg" alt="OpenIDEA" height="56">
  </picture>
</p>

<p align="center">
  本项目是 <a href="https://github.com/l0ng-ai/openidea">OpenIDEA</a> 的非官方分支，专注于优化 Python 开发体验。
</p>

<p align="center">
  <a href="README.md">English</a> · 简体中文 · <a href="README.tr.md">Türkçe</a> · <a href="README.az.md">Azərbaycanca</a> · <a href="README.ru.md">Русский</a> · <a href="README.ja.md">日本語</a> · <a href="README.ar.md">العربية</a>
</p>

从 [Releases](https://github.com/o-water-o/pyidea/releases/latest) 下载 Linux、Windows 或 Intel Mac 安装包。后续版本请在同一页面手动更新。

## 主要改进

- 关键词和局部变量名即时补全，无需等待语言服务器。
- 暂停输入后再检查语法，减少代码未写完时的误报和红线闪烁。
- 默认使用 **ty** 提供类型检查、代码补全和定义跳转。
- ty 和 Ruff 在 OpenIDEA 中只需安装一次，切换项目或虚拟环境无需重装。

## 从源码运行

装好[构建依赖](docs/zh/contribute/setup.mdx#前置条件)后，在本仓库根目录依次运行 `pnpm install` 和 `pnpm tauri dev`。

## 许可证

[Apache 2.0](LICENSE)。随附的第三方资源列在 [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md) 中。

<sub>与 JetBrains 无关联。IntelliJ IDEA 是 JetBrains s.r.o. 的商标。</sub>
