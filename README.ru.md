<p align="center">
  <a href="README.md">English</a> · <strong>Русский</strong>
</p>

<p align="center">
  <a href="https://leocallidus.github.io/starr-keymapper/ru/"><img src="assets/icons/hicolor/scalable/apps/org.starrkeymapper.Settings.svg" width="92" height="92" alt="Starr Keymapper"></a>
</p>

<h1 align="center">Starr Keymapper</h1>

<p align="center">Управляйте Android-приложениями в DroidLoom с клавиатуры и мыши на Linux.</p>

<p align="center">
  <a href="https://github.com/leocallidus/starr-keymapper/releases/latest"><img src="https://img.shields.io/github/v/release/leocallidus/starr-keymapper?label=release&amp;color=5534d9&amp;sort=date" alt="Последняя стабильная версия"></a>
  <a href="https://github.com/leocallidus/starr-keymapper/actions/workflows/packages.yml"><img src="https://img.shields.io/github/actions/workflow/status/leocallidus/starr-keymapper/packages.yml?branch=main&amp;label=packages&amp;logo=githubactions&amp;logoColor=white" alt="Статус сборки пакетов Linux"></a>
  <a href="https://leocallidus.github.io/starr-keymapper/ru/book/start/compatibility.html"><img src="https://img.shields.io/badge/Linux-x86__64-5534d9?logo=linux&amp;logoColor=white" alt="Linux x86_64"></a>
  <a href="https://leocallidus.github.io/starr-keymapper/ru/book/start/compatibility.html"><img src="https://img.shields.io/badge/KDE_Plasma-Wayland-285ba0?logo=kde&amp;logoColor=white" alt="KDE Plasma · Wayland"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-315c54" alt="GPL-3.0-or-later"></a>
</p>

<p align="center">
  <a href="#быстрый-старт">Быстрый старт</a> ·
  <a href="https://leocallidus.github.io/starr-keymapper/ru/#download">Скачать</a> ·
  <a href="https://leocallidus.github.io/starr-keymapper/ru/book/">Руководство</a> ·
  <a href="https://leocallidus.github.io/starr-keymapper/ru/changelog/">История версий</a> ·
  <a href="https://github.com/leocallidus/starr-keymapper/issues">Сообщить об ошибке</a>
</p>

<p align="center">
  <a href="https://leocallidus.github.io/starr-keymapper/ru/#demo"><img src="site/media/ru/preview.png" width="840" alt="В редакторе раскладки метка пробела стоит на кнопке воспроизведения"></a>
</p>

<p align="center"><em>Настоящий редактор Starr на примере учебного плеера. <a href="https://leocallidus.github.io/starr-keymapper/ru/#example">Посмотрите, как пробел запускает плеер</a>.</em></p>

Поставьте метку на кнопку воспроизведения, назначьте <kbd>Пробел</kbd> и сохраните раскладку. В игре тот же пробел может отвечать за атаку, <kbd>W</kbd> <kbd>A</kbd> <kbd>S</kbd> <kbd>D</kbd> за движение, а мышь — за прицел. Starr хранит раскладки отдельно для каждого приложения и ставит управление на паузу при смене окна Android.

## Быстрый старт

Для первого касания откройте **настройки Android**. Выберите строку, которая ведёт в подменю. Так вы сразу увидите результат и ничего не измените в настройках.

### 1. Проверьте систему

Пример рассчитан на стабильную версию **Starr v0.5.5-5** для **Arch Linux x86_64** с KDE Plasma, Wayland, пользовательским сеансом systemd и GTK 4.18 или новее. Если Android ещё не установлен, [начните с DroidLoom](https://leocallidus.github.io/starr-keymapper/ru/book/start/droidloom.html).

```sh
pacman -Q gtk4 droidloom-runtime droidloom-image
droidloomctl status
droidloomctl launch com.android.settings
```

Установите **одинаковые версии** `droidloom-runtime` и `droidloom-image` начиная с `0.1.0-63`. Starr проверяет совместимость при запуске. **Starr 0.5.5-5 совместим с DroidLoom 0.1.0-75** (ABI 10). [Результаты проверок](https://leocallidus.github.io/starr-keymapper/ru/book/start/compatibility.html).

Попробуйте открыть подменю мышью. Если версии различаются или окно не открывается, [проверьте совместимость](https://leocallidus.github.io/starr-keymapper/ru/book/start/compatibility.html) до установки Starr.

### 2. Скачайте, проверьте и установите пакет

Сохраните [пакет Arch](https://github.com/leocallidus/starr-keymapper/releases/download/v0.5.5-5/starr-keymapper-0.5.5-5-x86_64.pkg.tar.zst) и [SHA256SUMS](https://github.com/leocallidus/starr-keymapper/releases/download/v0.5.5-5/SHA256SUMS) из одного выпуска в пустой каталог. Откройте в нём терминал.

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Продолжайте, только если рядом с **именем пакета** стоит `ЦЕЛ` или `OK`. Для другой версии возьмите соответствующий файл и команду на [странице загрузок](https://leocallidus.github.io/starr-keymapper/ru/#download).

```sh
sudo pacman -U ./starr-keymapper-0.5.5-5-x86_64.pkg.tar.zst
```

> [!IMPORTANT]
> При перезапуске DroidLoom все окна Android закроются. Сохраните работу и закройте приложения. Выполните следующие команды от имени пользователя рабочего стола.

```sh
systemctl --user daemon-reload
systemctl --user restart droidloom.service
```

### 3. Откройте подменю пробелом

1. Запустите **Starr Keymapper** из меню приложений. Выберите **«Добавить приложение…»**, найдите `com.android.settings`, нажмите **«Добавить»**, затем **«Открыть приложение»**.
2. В окне Android нажмите <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>F9</kbd>. Если редактор попросит проверить полотно, выберите **«Проверить полотно»** и укажите два противоположных угла изображения Android. Оставьте заголовок окна и пустые поля за рамкой.
3. Выберите **«Быстрое касание»**, проверьте назначение пробела и перетащите центр метки на выбранную строку.
4. Нажмите **«Сохранить»**, включите управление клавишей <kbd>F8</kbd> и один раз нажмите <kbd>Пробел</kbd>. Должно открыться подменю. Нажмите <kbd>F8</kbd> ещё раз для паузы.

Starr касается точки на экране. Если прокрутить список, под меткой окажется другая строка. [Посмотрите на примере со снимками](https://leocallidus.github.io/starr-keymapper/ru/book/start/first-tap.html), как совместить метку с кнопкой.

<details>
<summary>Где найти приложение Android в Starr</summary>

![Каталог Starr со строкой настроек Android и идентификатором пакета](site/media/ru/apps.png)

Ищите приложение по названию или идентификатору пакета. У нескольких значков одного пакета общие раскладки. После команды **«Убрать из Starr»** приложение останется в Android. При повторном добавлении Starr вернёт сохранённые раскладки.

</details>

## Загрузки и версии

**30 декабря 2026 года мы проверили [Starr v0.5.5-5](https://github.com/leocallidus/starr-keymapper/releases/tag/v0.5.5-5) с DroidLoom 0.1.0-75.** Starr 0.5.5-5 исправляет запуск Android после изменения способа определения пользователя Android Composer в DroidLoom 0.1.0-75. Обновлённый presenter для ABI 10 работает с запущенной ячейкой и сохраняет ваши раскладки.

На Arch Linux проверили запуск Android, открытие приложений и настроек, касания, одновременное управление с клавиатуры и мыши, смену окна, F8, редактор и сохранённые раскладки. На Debian 13 и Fedora 44 проверили пакеты, проверку совместимости и запуск настроек. AppImage запустился на всех трёх системах. [Подробности проверки](https://leocallidus.github.io/starr-keymapper/ru/book/start/compatibility.html).

| Система x86_64 | Пакет | Установка |
| --- | --- | --- |
| Arch Linux | [`starr-keymapper-0.5.5-5-x86_64.pkg.tar.zst`](https://github.com/leocallidus/starr-keymapper/releases/download/v0.5.5-5/starr-keymapper-0.5.5-5-x86_64.pkg.tar.zst) | [Установить через pacman](https://leocallidus.github.io/starr-keymapper/ru/book/install/arch.html) |
| Debian 13 | [`starr-keymapper_0.5.5-5_amd64.deb`](https://github.com/leocallidus/starr-keymapper/releases/download/v0.5.5-5/starr-keymapper_0.5.5-5_amd64.deb) | [Установить через APT](https://leocallidus.github.io/starr-keymapper/ru/book/install/deb.html) |
| Fedora 44 | [`starr-keymapper-0.5.5-5.x86_64.rpm`](https://github.com/leocallidus/starr-keymapper/releases/download/v0.5.5-5/starr-keymapper-0.5.5-5.x86_64.rpm) | [Установить через DNF](https://leocallidus.github.io/starr-keymapper/ru/book/install/rpm.html) |
| AppImage | [`Starr-Keymapper-0.5.5-5-x86_64.AppImage`](https://github.com/leocallidus/starr-keymapper/releases/download/v0.5.5-5/Starr-Keymapper-0.5.5-5-x86_64.AppImage) | [Подключить к DroidLoom](https://leocallidus.github.io/starr-keymapper/ru/book/install/appimage.html) |

На [странице загрузок](https://leocallidus.github.io/starr-keymapper/ru/#download) собраны проверенные стабильные пакеты, контрольные суммы и исходники. На другой ОС прокрутите страницу ниже уведомления о Linux, чтобы скачать пакет для второго компьютера. Перед подключением [AppImage](https://leocallidus.github.io/starr-keymapper/ru/book/install/appimage.html) сохраните раскладки и удалите системный пакет Starr, если он установлен. Перед удалением AppImage отключите его командой `--disconnect`.

## Своя раскладка

В меню **«Раскладки»** можно создать или переименовать раскладку. Если кнопки при повороте окна меняют положение, сохраните отдельные раскладки для портретной и альбомной ориентации. Добавьте элемент, поставьте его на полотно и выберите привязку. Для движения назначьте клавиши. Для касания и прицела подойдут и кнопки мыши.

| Задача | Элемент | Что настроить |
| --- | --- | --- |
| Двигаться в разных направлениях | [Стик](https://leocallidus.github.io/starr-keymapper/ru/book/editor/stick.html) | Совместите центр с виртуальным стиком и задайте радиус. |
| Нажимать или удерживать кнопку | [Тап](https://leocallidus.github.io/starr-keymapper/ru/book/editor/tap.html) | Назначьте клавишу или кнопку мыши. Касание длится до отпускания. Для короткого импульса включите «Одиночный тап». |
| Направлять жест к курсору | [Прицел](https://leocallidus.github.io/starr-keymapper/ru/book/editor/aim.html) | Укажите точку отсчёта, радиус и чувствительность. |
| Касаться и прицеливаться одной кнопкой | [Тап / прицел](https://leocallidus.github.io/starr-keymapper/ru/book/editor/tap-aim.html) | Начните со 120 мс. Если короткое нажатие срабатывает как удержание, повысьте порог. Диапазон от 60 до 450 мс. |

После вставки элемента проверьте его привязку. Если клавиша занята, копия останется выключенной. Назначьте свободную клавишу и включите элемент. Starr поддерживает до 16 одновременных касаний, включая обычный щелчок мышью. Клавиши одного игрового стика остаются взаимоисключающими, если вы объединили элементы в группу. [Привязки, группы и конфликты](https://leocallidus.github.io/starr-keymapper/ru/book/editor/bindings.html)

### Клавиатура и мышь

| Клавиши | Действие в приложении или редакторе |
| --- | --- |
| <kbd>F8</kbd> | Включить управление в активном окне или поставить на паузу |
| <kbd>Tab</kbd> | Отменить прицеливание без выполнения действия |
| <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>F9</kbd> | Открыть редактор. Для этого также есть кнопка Starr |
| <kbd>Shift</kbd> + щелчок | Добавить элемент к выделению |
| <kbd>Ctrl</kbd> + <kbd>C</kbd> / <kbd>V</kbd> / <kbd>Z</kbd> | Скопировать, вставить или отменить изменение |
| <kbd>Ctrl</kbd> + колесо / перетаскивание средней кнопкой / <kbd>Ctrl</kbd> + <kbd>0</kbd> | Изменить масштаб, переместить полотно или вернуть исходный вид |
| <kbd>Esc</kbd> | Отменить назначение клавиши или выйти из редактора |

- Включите [«Показывать управление в игре»](https://leocallidus.github.io/starr-keymapper/ru/book/display/hints.html), чтобы видеть подсказки активных клавиш.
- В Desktop выберите приложение, **Лимит FPS** и [формат счётчика](https://leocallidus.github.io/starr-keymapper/ru/book/display/fps.html). По умолчанию лимит следует частоте экрана. В паре **120 / 60** слева показаны кадры приложения, справа — кадры на экране. Если приложение не подхватило новый лимит, перезапустите его.
- В [меню «Язык»](https://leocallidus.github.io/starr-keymapper/ru/book/display/language.html) выберите **«Автоматически»**, **English** или **«Русский»**. В автоматическом режиме Starr учитывает язык сеанса Linux и при необходимости переходит на английский. Подписи клавиш следуют раскладке клавиатуры.

### Как отменить прицеливание

**В Brawl Stars** верните курсор в кольцо под бойцом и отпустите кнопку, чтобы отменить атаку, Супер или гаджет. Небольшой проскок за кольцо не включает прицел снова. Чтобы сменить направление, продолжайте удерживать кнопку и выведите курсор дальше за кольцо. Например, чтобы перевести прицел гаджета сверху вниз, удерживайте `F` и проведите курсор через кольцо вниз.

**В любом приложении с версии 0.4.2** можно удерживать кнопку прицеливания и довести курсор до нижнего края изображения Android. После этого отпустите кнопку в любом месте. Для нового прицеливания нажмите её ещё раз.

Чтобы прицелиться вниз, отпустите кнопку чуть выше края. Высота полосы отмены составляет около 11 пикселей в Full HD и 14 пикселей при 2560×1440. Если полотно обрезано, ориентируйтесь на его нижнюю границу. Для отмены с клавиатуры используйте <kbd>Tab</kbd>.

## Раскладки Brawl Stars

Brawl Stars всегда закреплена в Starr. Нажмите **«Открыть игру»**. В разделе **«Локальные раскладки»** выберите **Smart FullHD** для полотна 1920×1080 или **Smart 2K** для 2560×1440 и нажмите **«Выбрать»**. При первом запуске Starr учитывает размер игрового окна. Обновление сохраняет прежний выбор. После правки встроенной раскладки вы получите собственную копию.

| Клавиша или кнопка | Действие в Smart |
| --- | --- |
| W, A, S, D | Движение |
| Пробел | Быстрая атака |
| Правая кнопка мыши | Удерживайте для прицеливания по курсору и отпустите для атаки |
| E / Q | Супер с направлением / быстрый Супер |
| F | Нажмите для гаджета или удерживайте для прицеливания |
| R | Гиперзаряд |
| Tab | Отмена прицела |

<details>
<summary>Размер окна, копии Smart и отслеживание бойца</summary>

Выбор раскладки сохраняет разрешение игры. Чтобы задать размер окна для Brawl Stars, закройте игру и выполните команду. Для FullHD подставьте `1920` и `1080`.

```sh
droidloomctl window-mode windowed --width 2560 --height 1440 --package com.supercell.brawlstars
```

Откройте игру снова. При масштабе рабочего стола 100% сравните `geometry.display` и `geometry.logical` в разделе **«Копировать диагностику»**. Если панели отнимают часть высоты, [настройте правило KWin для этого окна](https://leocallidus.github.io/starr-keymapper/ru/book/game/display.html). Команда **«Создать Smart»** добавляет отдельную раскладку. **«Добавить из Smart»** дополняет текущую и сохраняет занятые привязки.

При включённом управлении Starr обрабатывает кадры локально без записи. Он ищет кольцо под бойцом, а при перекрытии кольца использует зелёную метку. Если пропали оба ориентира, прицел сохраняет последнюю точку до появления ориентира или окончания жеста. Через 450 мс новые жесты начинаются от сохранённой точки. По умолчанию это `(1280, 752)` для 2K и `(960, 564)` для FullHD. Чтобы изменить её, выберите **«Ручной прицел» → «Указать точку отсчёта»**. [Распознавание бойца и поправка на перспективу](https://leocallidus.github.io/starr-keymapper/ru/book/game/tracking.html) работают только в Brawl Stars.

Если отпустить кнопку в нейтральной зоне, атака отменится. После выхода за верхнюю или боковую границу полотна удерживайте кнопку и верните курсор в область прицеливания за пределами центра. После Tab или смены фокуса начните удержание заново.

</details>

## Если что-то пошло не так

| Симптом | Что проверить |
| --- | --- |
| Нет кнопки Starr | Нажмите **«Проверить снова»**. Если проверка совместимости не прошла, DroidLoom использует штатный ввод. [Проверьте состояние службы](https://leocallidus.github.io/starr-keymapper/ru/book/help/startup.html). |
| F8 не действует | Перейдите в окно добавленного приложения, выйдите из поля ввода, отпустите клавиши и нажмите F8. [Как работает фокус](https://leocallidus.github.io/starr-keymapper/ru/book/apps/windows.html). |
| Все касания смещены | После поворота или изменения размера заново проверьте [границы полотна](https://leocallidus.github.io/starr-keymapper/ru/book/editor/canvas.html). Выбирайте **«Всё полотно»**, только если изображение Android занимает всю область. |
| Не работает одна клавиша | Проверьте, назначена ли она и нет ли конфликта в [инспекторе](https://leocallidus.github.io/starr-keymapper/ru/book/editor/bindings.html). |

В [сообщении об ошибке](https://github.com/leocallidus/starr-keymapper/issues/new) укажите версии Starr и DroidLoom, тип сеанса и короткий сценарий воспроизведения. Перед публикацией проверьте вывод **«Копировать диагностику»** и `journalctl --user -u droidloom.service`. Уберите личные пути и названия приложений. [Сбор диагностики](https://leocallidus.github.io/starr-keymapper/ru/book/help/diagnostics.html) · [Локальные данные](https://leocallidus.github.io/starr-keymapper/ru/book/reference/privacy.html)

## Резервная копия, обновление и удаление

Для одной раскладки выберите **«Экспорт…»** или **«Экспорт черновика…»**, пока открыт редактор. Для восстановления выберите то же приложение и нажмите **«Импорт…»**. Чтобы [сохранить всё](https://leocallidus.github.io/starr-keymapper/ru/book/maintenance/config.html), сохраните изменения, закройте редактор и настройки, затем скопируйте весь каталог.

```sh
dir="${XDG_CONFIG_HOME:-$HOME/.config}/starr-keymapper"
backup=$(mktemp -d "$HOME/starr-backup.XXXXXXXX") &&
  cp -a "$dir" "$backup/" && echo "$backup"
```

В `applications.json` хранится список приложений. У каждого пакета свой файл `applications/<пакет>/profiles-v2.json`. Для Brawl Stars используется `profiles-v2.json` в корне каталога. Сохраните старый `profile.json` для отката и `language.json`, `ui.json`, `fps.json`, `controls.json` для восстановления настроек.

Чтобы [удалить Starr на Arch](https://leocallidus.github.io/starr-keymapper/ru/book/maintenance/remove.html), сохраните работу в Android, выполните `sudo pacman -R starr-keymapper` и повторите обе команды `systemctl` из второго шага. Откройте настройки Android и проверьте обычный щелчок. Перед сменой версии прочитайте об [обновлении](https://leocallidus.github.io/starr-keymapper/ru/book/maintenance/update.html) и [возврате к предыдущей версии](https://leocallidus.github.io/starr-keymapper/ru/book/maintenance/rollback.html).

## Сборка и участие в проекте

Начиная со сборки 0.5.5-4 пакет содержит два варианта оконного модуля DroidLoom для протоколов ввода ABI 9 и 10. При запуске служба сверяет версии установленных пакетов, проверяет интерфейсы Wayland, Android Composer и InputFlinger и выбирает модуль по ABI. Composer и InputFlinger должны указывать один и тот же протокол.

После установки выполните `/usr/lib/starr-keymapper/check-droidloom` или запустите AppImage с аргументом `--check`. При успехе вы увидите версию DroidLoom. Если проверка не пройдёт, сохранится штатное управление. Причину можно найти в журнале `journalctl --user -u droidloom.service`.

Для Arch понадобятся base-devel, Git, Rust, pkgconf, GTK 4.18+, libxkbcommon, шрифты Noto и совместимая пара пакетов DroidLoom. Выполните команды из корня репозитория или распакованного архива исходников от имени обычного пользователя.

```sh
cargo test --workspace --locked
cd packaging/arch
makepkg
pacman -Qp ./starr-keymapper-*.pkg.tar.zst
```

Рецепт проверяет контрольные суммы обоих архивов DroidLoom и собирает оконные модули и приложение настроек с зафиксированными версиями зависимостей. В [руководстве по сборке](https://leocallidus.github.io/starr-keymapper/ru/book/reference/build.html) описаны подготовка окружения и проверка пакета.

| Часть проекта | Исходники |
| --- | --- |
| Привязки, профили и обработка ввода | [crates/core](https://github.com/leocallidus/starr-keymapper/tree/main/crates/core) |
| Настройки и каталог приложений | [crates/settings](https://github.com/leocallidus/starr-keymapper/tree/main/crates/settings) |
| Интеграция с окном DroidLoom | [integration](https://github.com/leocallidus/starr-keymapper/tree/main/integration) |
| Пакеты Linux и выпуск версий | [packaging](https://github.com/leocallidus/starr-keymapper/tree/main/packaging) |
| Сайт на Astro, пример с Motion и обе книги mdBook | [Руководство для авторов сайта](https://github.com/leocallidus/starr-keymapper/blob/main/site/README.ru.md) |

Приложите к изменению пример воспроизведения и результаты тестов. Если меняли интерфейс, проверьте оба языка и добавьте снимок без личных данных. Режим `starr-probe` предназначен для испытательного стенда.

Starr Keymapper распространяется под [GPL-3.0-or-later](LICENSE). [Сведения о сторонних материалах](https://leocallidus.github.io/starr-keymapper/licenses/credits.txt). Brawl Stars — товарный знак Supercell. Starr — независимый проект.
