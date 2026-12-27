**MISH Effects** is published by **SANYECHKA PRODUCTION**. It is free: open source under the GPL, no account, no telemetry.

| System | File |
|---|---|
| macOS, Apple silicon | `macos-arm64.dmg` |
| macOS, Intel | `macos-x86_64.dmg` |
| Windows 10 and 11 | `windows-…-setup.exe` |
| Ubuntu 22.04, Debian 12 and newer | `.deb` |
| Fedora | `.rpm` |
| Other Linux | `.tar.gz` |

This is an alpha, and the installers are not signed yet, so the system asks first. macOS: after it refuses, System Settings → Privacy & Security → Open Anyway. Windows: More info → Run anyway.

What is in it: [CHANGELOG.md](https://github.com/SANYECHKA-PRODUCTION/mish-effects/blob/main/CHANGELOG.md). Found a bug? [Issues](https://github.com/SANYECHKA-PRODUCTION/mish-effects/issues). `library-sources.tar` has the source of every library inside, `SHA256SUMS.txt` the checksums of all files.

Was a file really built by us? `gh attestation verify <file> --repo SANYECHKA-PRODUCTION/mish-effects` says so.

---

**MISH Effects** выпускает **SANYECHKA PRODUCTION**. Программа свободная: открытый код под GPL, без учётной записи и без слежки.

Это альфа, и установщики пока без подписи, поэтому система переспросит. macOS: после отказа «Системные настройки» → «Конфиденциальность и безопасность» → «Все равно открыть». Windows: «Подробнее» → «Выполнить в любом случае».

Нашли ошибку? Напишите в [Issues](https://github.com/SANYECHKA-PRODUCTION/mish-effects/issues), можно по-русски. Проверить, что файл собрали действительно мы: `gh attestation verify <файл> --repo SANYECHKA-PRODUCTION/mish-effects`.
