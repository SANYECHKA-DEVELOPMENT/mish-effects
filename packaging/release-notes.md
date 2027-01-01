The third release of **MISH Effects**, a free program for motion graphics and compositing, from **SANYECHKA DEVELOPMENT**. Open source under the GPL, no account, no telemetry.

**Have 0.2.0? It gets this one itself.** The window that tells of a newer version has "Download and install": the program gets the package, keeps it only if we signed for it, and puts it in place when it closes, or at once with "Restart now". Nothing is installed without asking, and `mish --update` does the same from a terminal. With a `.deb` or an `.rpm` it hands you the checked package and leaves the rest to your system. From 0.1.0 you fetch a file below by hand, once.

**New since 0.2.0:**

- **SVG files come in as shapes.** A logo or a drawing becomes a composition of its size, with groups, paths, fills, strokes and gradients that you can change and animate. Clips, transparency and blending modes come along. Text, pictures, patterns, masks and filters do not yet, and the program lists what was left out.
- **Eleven effects on colours.** Brightness & Contrast, Channel Mixer, Vibrance, Black & White with a weight for each colour, Gamma, Pedestal and Gain, Selective Colour, Equalize and Colour Cycle; and Change Colour, Replace Colour and Leave One Colour, which choose a colour together with its shadows and lights. `examples/shades.mish` has them.
- **Four transitions.** Iris, which may be a star, Blinds, Block Dissolve, and Turning Cards that can have another layer on their back. `examples/transitions.mish` has them.

All of it in fourteen languages.

**What it cannot do yet:** 3D, painting on layers, plugins. It is an alpha: save often and keep a copy of what matters.

| System | File |
|---|---|
| macOS, Apple silicon | `macos-arm64.dmg` |
| macOS, Intel | `macos-x86_64.dmg` |
| Windows 10 and 11 | `windows-…-setup.exe` |
| Ubuntu 22.04, Debian 12 and newer | `.deb` |
| Fedora | `.rpm` |
| Other Linux | `.tar.gz` |

The installers carry no signature that macOS or Windows knows yet, so the system asks first. macOS: after it refuses, System Settings → Privacy & Security → Open Anyway. Windows: More info → Run anyway.

What is in it: [CHANGELOG.md](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/blob/main/CHANGELOG.md). Found a bug? [Issues](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/issues). `library-sources.tar` has the source of every library inside.

Was a file really built by us? `SHA256SUMS.txt` has the checksums of all files and `SHA256SUMS.txt.sig` our signature of that list, which the program checks before it installs anything; how to check it by hand is in [docs/PACKAGING.md](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/blob/main/docs/PACKAGING.md#updates-from-inside-the-program). And `gh attestation verify <file> --repo SANYECHKA-DEVELOPMENT/mish-effects` says that GitHub built it from this repository.

---

Третий выпуск **MISH Effects**, свободной программы для моушн-дизайна и композитинга, от **SANYECHKA DEVELOPMENT**. Открытый код под GPL, без учётной записи и без слежки.

**У вас 0.2.0? Эту версию она заберёт сама.** В окне о новой версии есть «Скачать и установить»: программа берёт пакет, оставляет его, только если он подписан нами, и ставит на место, когда закрывается, или сразу по кнопке «Перезапустить сейчас». Без спроса ничего не ставится, а `mish --update` делает то же из терминала. С `.deb` и `.rpm` она отдаёт проверенный пакет, а остальное делает ваша система. С 0.1.0 файл нужно один раз скачать руками.

**Новое после 0.2.0:**

- **Файлы SVG приходят фигурами.** Логотип или рисунок становится композицией своего размера, с группами, контурами, заливками, обводками и градиентами, которые можно менять и анимировать. Обрезка, прозрачность и режимы наложения переносятся. Текст, картинки, узоры, маски и фильтры пока нет, и программа перечисляет, что пропущено.
- **Одиннадцать эффектов для цвета.** «Яркость и контраст», «Микшер каналов», «Красочность», «Чёрно-белое» с весом для каждого цвета, «Гамма, подъём и усиление», «Выборочная коррекция цвета», «Выравнивание тонов» и «Цвета по кругу»; а «Изменение цвета», «Замена цвета» и «Оставить один цвет» выбирают цвет вместе с его тенями и светами. Все в `examples/shades.mish`.
- **Четыре перехода.** «Диафрагма», которая может быть звездой, «Жалюзи», «Растворение блоками» и «Поворот карточек», у которых на обороте может быть другой слой. Все в `examples/transitions.mish`.

Всё это на четырнадцати языках.

**Чего пока нет:** 3D, рисования по слою, плагинов. Это альфа: сохраняйтесь почаще и держите копию важного.

У установщиков пока нет подписи, которую знают macOS и Windows, поэтому система переспросит. macOS: после отказа «Системные настройки» → «Конфиденциальность и безопасность» → «Все равно открыть». Windows: «Подробнее» → «Выполнить в любом случае».

Нашли ошибку? Напишите в [Issues](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/issues), можно по-русски. Проверить, что файл собрали действительно мы: в `SHA256SUMS.txt` суммы всех файлов, в `SHA256SUMS.txt.sig` наша подпись этого списка, её программа сверяет перед установкой; как сверить руками, написано в [docs/PACKAGING.md](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/blob/main/docs/PACKAGING.md#updates-from-inside-the-program). А `gh attestation verify <файл> --repo SANYECHKA-DEVELOPMENT/mish-effects` скажет, что GitHub собрал его из этого репозитория.
