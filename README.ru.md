<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="src-tauri/icons/source/openidea-wordmark-dark.svg">
    <img src="src-tauri/icons/source/openidea-wordmark.svg" alt="OpenIDEA" height="56">
  </picture>
</p>

<p align="center">
  Неофициальный форк <a href="https://github.com/l0ng-ai/openidea">OpenIDEA</a> для разработки на Python.
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.az.md">Azərbaycanca</a> · Русский · <a href="README.ja.md">日本語</a> · <a href="README.ar.md">العربية</a>
</p>

Скачайте установщик для Linux, Windows или Mac с процессором Intel в разделе [Releases](https://github.com/o-water-o/pyidea/releases/latest). Обновления устанавливаются вручную с той же страницы.

## Основные улучшения

- Подсказки для ключевых слов и локальных переменных появляются сразу, без ожидания ответа языкового сервера.
- Проверка синтаксиса запускается после паузы в наборе. Ложных предупреждений стало меньше, а красные подчёркивания мигают реже.
- По умолчанию **ty** отвечает за проверку типов, автодополнение и переход к определению.
- Достаточно один раз установить ty и Ruff через OpenIDEA, чтобы использовать их в разных проектах и виртуальных окружениях.

## Запуск из исходного кода

Установите [необходимые инструменты](docs/en/contribute/setup.mdx#prerequisites), затем в корне этого репозитория выполните `pnpm install` и `pnpm tauri dev`.

## Лицензия

[Apache 2.0](LICENSE). Включённые в поставку сторонние ресурсы перечислены в [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md).

<sub>OpenIDEA не связан с JetBrains. IntelliJ IDEA — товарный знак JetBrains s.r.o.</sub>
