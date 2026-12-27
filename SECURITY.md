# Security

*[По-русски ниже](#безопасность)*

**Found a hole? Tell us privately:** [open a report](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/security/advisories/new) (Security tab, “Report a vulnerability”). Only the maintainers see it. Please do not put it into Issues before there is a fix.

**What helps:** what somebody could do with it, the steps or a file that shows it, the version (lower right corner of the window) and your system.

**What counts:** a project, a media file or an expression that

- runs code or starts a program;
- reads or writes files other than the ones that were opened;
- reaches the network;
- gets out of the process that media files are read in.

An ordinary crash or a wrong picture is a bug: [Issues](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/issues) are the place for it.

**Which versions:** the newest one. MISH Effects is an alpha made by three people, so there are no fixes for older builds and no promised dates. We answer in the report and say there when it is fixed.

**What protects you today:** media files are read by a separate process without network, without writing and without any file but the ones you opened ([ADR 020](docs/adr/020-sandbox.md)). Where the system does not allow that, the program works without it, and `mish-cli probe` says so. The program itself goes online only to look for a new version, and only if you let it. More in [ARCHITECTURE.md](docs/ARCHITECTURE.md#security).

## Безопасность

**Нашли уязвимость? Напишите нам закрыто:** [новое сообщение](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/security/advisories/new) (вкладка Security, «Report a vulnerability»). Его видят только разработчики. Пожалуйста, не пишите о ней в Issues, пока она не исправлена.

**Что поможет:** что с её помощью можно сделать, шаги или файл, на котором её видно, версия программы (правый нижний угол окна) и ваша система.

**Что считается уязвимостью:** проект, медиафайл или выражение

- выполняет чужой код или запускает программу;
- читает или пишет файлы, кроме тех, что были открыты;
- выходит в сеть;
- выбирается из процесса, в котором читаются медиафайлы.

Обычное падение или неверная картинка это ошибка, о ней пишите в [Issues](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/issues).

**Какие версии:** самая новая. MISH Effects это альфа, её делают три человека, поэтому старые сборки мы не чиним и сроков не обещаем. Отвечаем в самом сообщении и там же пишем, когда исправлено.

**Что защищает уже сейчас:** медиафайлы читает отдельный процесс без сети, без записи и без доступа к файлам, кроме открытых вами ([ADR 020](docs/adr/020-sandbox.md)). Где система этого не позволяет, программа работает и так, а `mish-cli probe` об этом говорит. Сама программа выходит в сеть только за новой версией и только с вашего разрешения. Подробнее в [ARCHITECTURE.md](docs/ARCHITECTURE.md#security).
