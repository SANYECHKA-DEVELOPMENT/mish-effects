The second release of **MISH Effects**, a free program for motion graphics and compositing, from **SANYECHKA DEVELOPMENT**. Open source under the GPL, no account, no telemetry.

**This is the last update you fetch yourself.** From this version on the window that tells of a newer one has "Download and install": the program gets the package, keeps it only if we signed for it, and puts it in place when it closes, or at once with "Restart now". Nothing is installed without asking, and `mish --update` does the same from a terminal. With a `.deb` or an `.rpm` it hands you the checked package and leaves the rest to your system.

**New since 0.1.0:**

- **Masks that keep up.** Draw around somebody on one frame, and the mask changes its shape with them on the others. Put one frame right, and the frames around it are found again; what you set by hand is never touched.
- **Objects of a render, by a click.** Matte From Objects cuts any object out of an EXR file with Cryptomatte, with exact edges, without a key or a mask.
- **Keying to the end.** Keys move and soften their own edge, a trembling edge is held steady, spill is taken away more strongly, and `examples/greenscreen.mish` is a green-screen shot finished as a film.
- **Time and motion.** Frames nobody shot for slow motion, a rolling shutter put upright, grain taken away and given back.
- **Sound that is seen.** A spectrum and a wave drawn from the sound of a layer or of a whole composition.
- **More blurs.** Box, Channel and Edge-Preserving Blur, and a lens that takes its strength from a depth map.
- **Grading in one effect.** Grade has white balance, tones, curves, colour wheels, a second colour and a vignette, with a histogram of the result; a histogram stands above Levels and Curves too.
- **More that draws and bends.** Scribble, Running Lights, Writing Brush and Spreading Rings draw; Reshape turns one outline of the picture into another, and Smear pulls a part of it along a path.
- **Letters become masks**, curves can be drawn by their points alone, and a stopwatch in the Effect Controls says how long each effect takes.
- **Handing over.** The render queue writes HEVC and AV1 with 10 bits, VP9 and ProRes 4444 with a transparent background, GIF, APNG, WebP, and EXR with every layer by itself; and of a file with several sound tracks you choose which are heard.
- **Keyframes that say what they do**, selected by a rectangle, stretched with Alt, reversed, spaced and staggered.
- **Themes with letters, a picture and a drawing of their own**: one quiet mark in the title bar where a row of figures was, and a switch that leaves a theme its colours alone. All of it in fourteen languages.
- Large shapes and masks are drawn about twice as fast, and a picture of 20 000 pixels a side no longer takes 6 GB.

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

Второй выпуск **MISH Effects**, свободной программы для моушн-дизайна и композитинга, от **SANYECHKA DEVELOPMENT**. Открытый код под GPL, без учётной записи и без слежки.

**Это последнее обновление, за которым вы ходите сами.** С этой версии в окне о новой версии есть «Скачать и установить»: программа берёт пакет, оставляет его, только если он подписан нами, и ставит на место, когда закрывается, или сразу по кнопке «Перезапустить сейчас». Без спроса ничего не ставится, а `mish --update` делает то же из терминала. С `.deb` и `.rpm` она отдаёт проверенный пакет, а остальное делает ваша система.

**Новое после 0.1.0:**

- **Маски, которые поспевают.** Обведите человека на одном кадре, и на остальных маска меняет форму вместе с ним. Поправьте один кадр, и соседние найдутся заново; то, что вы поставили руками, не трогается.
- **Объекты рендера по щелчку.** «Мат из объектов» вырезает любой объект из файла EXR с Cryptomatte, с точными краями, без ключа и без маски.
- **Кеинг до конца.** Ключи сами двигают и смягчают свой край, дрожащий край успокаивается, зелёный отсвет убирается сильнее, а `examples/greenscreen.mish` это съёмка на зелёном фоне, доведённая до готового ролика.
- **Время и движение.** Кадры, которых никто не снимал, для замедления; исправление построчного затвора; зерно можно убрать и вернуть.
- **Звук, который видно.** Спектр и волна по звуку слоя или всей композиции.
- **Больше размытий.** По квадрату, по каналам, с сохранением краёв и размытие объектива, которое берёт силу из карты глубины.
- **Цветокоррекция одним эффектом.** Баланс белого, тона, кривые, цветовые круги, второй цвет и виньетка, с гистограммой результата; гистограмма теперь стоит и над «Уровнями» с «Кривыми».
- **Больше того, что рисует и гнёт.** «Штриховка», «Бегущие огни», «Пишущая кисть» и «Расходящиеся кольца» рисуют; «Превращение контура» делает из одного контура картинки другой, а «Размазывание» тянет её часть вдоль пути.
- **Буквы становятся масками**, кривые можно рисовать одними точками, а секундомер в параметрах эффектов показывает, сколько занимает каждый эффект.
- **Сдача работы.** Очередь рендера пишет HEVC и AV1 с 10 битами, VP9 и ProRes 4444 с прозрачным фоном, GIF, APNG, WebP и EXR с каждым слоем отдельно; а у файла с несколькими звуковыми дорожками вы выбираете, какие слышны.
- **Ключевые кадры, по которым видно, что они делают**: выделяются рамкой, растягиваются с Alt, разворачиваются, расставляются равномерно и лесенкой.
- **Темы со своим шрифтом, картиной и рисунком**: один спокойный знак в шапке вместо ряда фигурок и переключатель, который оставляет теме одни цвета. Всё это на четырнадцати языках.
- Большие фигуры и маски рисуются примерно вдвое быстрее, а картинка в 20 000 пикселей по стороне больше не занимает 6 ГБ.

**Чего пока нет:** 3D, рисования по слою, плагинов. Это альфа: сохраняйтесь почаще и держите копию важного.

У установщиков пока нет подписи, которую знают macOS и Windows, поэтому система переспросит. macOS: после отказа «Системные настройки» → «Конфиденциальность и безопасность» → «Все равно открыть». Windows: «Подробнее» → «Выполнить в любом случае».

Нашли ошибку? Напишите в [Issues](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/issues), можно по-русски. Проверить, что файл собрали действительно мы: в `SHA256SUMS.txt` суммы всех файлов, в `SHA256SUMS.txt.sig` наша подпись этого списка, её программа сверяет перед установкой; как сверить руками, написано в [docs/PACKAGING.md](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/blob/main/docs/PACKAGING.md#updates-from-inside-the-program). А `gh attestation verify <файл> --repo SANYECHKA-DEVELOPMENT/mish-effects` скажет, что GitHub собрал его из этого репозитория.
