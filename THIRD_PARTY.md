# Сторонний код и ресурсы

MISH Effects распространяется под GPL-3.0-only (файл `LICENSE`). Код из чужих проектов в репозиторий не копировался. Зависимости подключены через Cargo; `cargo deny` (`deny.toml`) пропускает только лицензии, совместимые с GPL-3.0.

Заметные зависимости и их лицензии:

| Что | Лицензия | Где используется |
|---|---|---|
| wgpu, naga | MIT OR Apache-2.0 | GPU |
| egui, eframe, egui_dock | MIT OR Apache-2.0 | интерфейс |
| Шрифты egui по умолчанию (epaint_default_fonts) | OFL-1.1, Ubuntu Font Licence 1.0 | интерфейс |
| ocio (порт OpenColorIO) | BSD-3-Clause | mish-color: OCIO на CPU и WGSL для GPU, ACES 1.3 и 2.0, LUT |
| rquickjs / QuickJS | MIT | эксперимент, позже mish-expr |
| resvg | Apache-2.0 OR MIT | `cargo xtask icons`, иконки интерфейса |
| ron | MIT OR Apache-2.0 | настройки окна и темы (eframe) |
| ureq, rustls, rustls-platform-verifier | MIT OR Apache-2.0 (rustls ещё ISC) | проверка обновлений по HTTPS |
| aws-lc-rs, aws-lc-sys (AWS-LC) | ISC, Apache-2.0, MIT, BSD-3-Clause | шифрование соединения для проверки обновлений |
| IBM Plex Sans, IBM Plex Mono (`assets/fonts`) | OFL-1.1, текст лицензии в `assets/fonts/OFL.txt` | шрифты интерфейса, буквы надписи |
| Шрифты тем (`assets/fonts/themes`): Alice, Caveat, Comfortaa, Didact Gothic, El Messiri, Forum, Gabriela, Jura, Kelly Slab, Kurale, Lobster, Marmelad, Old Standard TT, Oswald, Philosopher, Playfair Display, Podkova, Prata, Ruslan Display, Russo One, Tenor Sans, Underdog, Yeseva One | OFL-1.1, текст и авторы в файле `<имя>-OFL.txt` рядом с каждым | буквы интерфейса в темах; файлы не изменены (имена «Comfortaa», «Forum», «Gabriela», «Kelly Slab», «Lobster», «Playfair Display», «Ruslan Display», «Russo», «Tenor Sans», «Underdog» и «Yeseva» зарезервированы) |
| Картинки тем (`assets/themes/pictures`): Katsushika Hokusai, *The Great Wave off Kanagawa*, около 1830; Arkhip Kuindzhi, *Evening in Ukraine*, 1878, 1901; A. M. Smith, *Safety-Pin*, патент США № 226 460, 1880; Viggo Johansen, *Silent Night*, 1891; придворный художник Мин, *The Xianzong Emperor Enjoying the Lantern Festival*, 1485; Henry Joseph Redouté, *Les Roses*, 1817 (CC0, Cleveland Museum of Art); Nadežda Petrović, *Belgrade Suburb*, 1908; *Acacia dealbata*, лист журнала *The Garden*, 1892; Edwin Lord Weeks, *An Open-Air Restaurant, Lahore*, около 1889; Vasily Vereshchagin, *Taj Mahal Mausoleum, Agra*, 1874–1876; John Quidor, *The Headless Horseman Pursuing Ichabod Crane*, 1858; Taras Shevchenko, *Fire in the Kazakh Steppe*, 1848; Caspar David Friedrich, *Two Men Contemplating the Moon*, 1819–1820; El Greco, *View of Toledo*, около 1596–1600; Gustave Caillebotte, *Paris Street; Rainy Day*, 1877; Canaletto, *The Entrance to the Grand Canal, Venice*, 1730; Antônio Rafael Pinto Bandeira, *Landscape of Rio de Janeiro*, 1884; Wang Ximeng, *A Thousand Li of Rivers and Mountains*, 1113; Jeong Seon, *Clearing after Rain on Mount Inwang*, 1751; Boris Kustodiev, *Village Festival*, 1924 (CC0, The Metropolitan Museum of Art); Volodymyr Orlovsky, *Steppe*, год неизвестен; Frederic Edwin Church, *Our Banner in the Sky*, 1861; Robert S. Duncanson, *Landscape with Rainbow*, 1859; José María Velasco, *The Valley of Mexico from the Santa Isabel Mountain Range*, 1875; Johan Turi, рисунок оленьего стада и обоза к книге *Muitalus sámiid birra*, 1907; Ludwig Becker, *Border of the Mud-Desert near Desolation Camp*, 1861; Joseph Nāwahī, *Hilo Bay*, около 1868; John Constable, *Salisbury Cathedral from the Bishop's Grounds*, 1823; резная оконная решётка (джали), Индия, вторая половина XVI века (CC0, The Metropolitan Museum of Art); Emanuel de Witte, *Interior of the Portuguese Synagogue in Amsterdam*, 1680; *Pichhwai for the Festival of Cows*, Индия, конец XVIII века (CC0, The Metropolitan Museum of Art); Sesshū Tōyō, *View of Ama-no-Hashidate*, около 1501–1506; Kapur Singh, *The Golden Temple of Amritsar*, 1886; Étienne Léopold Trouvelot, *Part of the Milky Way*, 1881 | общественное достояние, у роз, Кустодиева, решётки и ткани с коровами CC0; источник, автор и что изменено у каждой в `SOURCES.md` рядом | фон панелей в темах |
| Урезанные Noto Sans (арабский, иврит, деванагари, бенгальский, тамильский, тайский), M PLUS 1p, ZCOOL XiaoWei, Gowun Dodum (`crates/mish-render/tests/scripts`) | OFL-1.1, текст и авторы в `OFL.txt` рядом | только тесты, в установщики не входят |
| imbl, imbl-sized-chunks | MPL-2.0+ | модель проекта (неизменяемые коллекции для undo) |

Знак MISH Effects и иконки интерфейса (`assets/icons`) нарисованы в этом репозитории (`tools/brand/brand.py`). Кривая знака построена по формуле Mish: f(x) = x · tanh(ln(1 + eˣ)). Буквы надписи взяты из IBM Plex Sans и переведены в кривые (`tools/brand/ttf.py`); сам шрифт не изменялся, файлы шрифтов распространяются без изменений вместе с лицензией OFL-1.1 (имя «Plex» зарезервировано за IBM).

В настройках есть раздел тем «Dota 2», пока пустой. Dota 2 это товарный знак Valve Corporation; MISH Effects с Valve не связан и ею не одобрен. Материалов из игры в репозитории нет.
