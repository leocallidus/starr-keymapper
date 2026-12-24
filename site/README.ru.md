<p align="center">
  <a href="README.md">English</a> · <strong>Русский</strong>
</p>

<p align="center">
  <a href="https://leocallidus.github.io/starr-keymapper/ru/"><img src="public/icons/starr.svg" width="92" height="92" alt="Starr Keymapper"></a>
</p>

<h1 align="center">Сайт Starr Keymapper</h1>

<p align="center">Двуязычный сайт Starr Keymapper с каталогом выпусков и иллюстрированным руководством.</p>

<p align="center">
  <a href="https://github.com/leocallidus/starr-keymapper/actions/workflows/site-publish.yml"><img src="https://img.shields.io/github/actions/workflow/status/leocallidus/starr-keymapper/site-publish.yml?branch=main&amp;label=pages&amp;logo=githubactions&amp;logoColor=white" alt="Статус публикации Pages"></a>
  <a href="package.json"><img src="https://img.shields.io/badge/Astro-7.5.1-5534d9?logo=astro&amp;logoColor=white" alt="Astro 7.5.1"></a>
  <a href="package.json"><img src="https://img.shields.io/badge/Motion-15.0.2-242633" alt="Motion 15.0.2"></a>
  <a href="https://leocallidus.github.io/starr-keymapper/ru/book/"><img src="https://img.shields.io/badge/docs-mdBook-5534d9?logo=mdbook&amp;logoColor=white" alt="mdBook"></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-315c54" alt="GPL-3.0-or-later"></a>
</p>

<p align="center">
  <a href="#быстрый-старт">Быстрый старт</a> ·
  <a href="https://leocallidus.github.io/starr-keymapper/ru/">Сайт</a> ·
  <a href="https://leocallidus.github.io/starr-keymapper/ru/book/">Руководство</a> ·
  <a href="https://leocallidus.github.io/starr-keymapper/ru/changelog/">История версий</a> ·
  <a href="../README.ru.md">О приложении</a>
</p>

<p align="center">
  <a href="https://leocallidus.github.io/starr-keymapper/ru/"><img src="screenshots/home-ru.png" width="840" alt="Главная страница Starr с интерактивным примером и кнопкой загрузки для Linux"></a>
</p>

Хотите **установить приложение**? Откройте [быстрый старт для Linux](https://leocallidus.github.io/starr-keymapper/ru/#quick-start). Дальше описана работа с исходниками сайта.

Страницы Astro, интерактивный пример на Motion и две книги mdBook публикуются вместе на GitHub Pages. Стартовая страница определяет язык браузера. Адреса [на английском](https://leocallidus.github.io/starr-keymapper/en/) и [на русском](https://leocallidus.github.io/starr-keymapper/ru/) открывают выбранную версию напрямую. Если перейти на другой язык внутри книги, сохранится текущая глава.

## Быстрый старт

Сборка проверена на Linux x86_64 с Node.js 26.15.0, npm 12.2.3 и mdBook 0.5.4. Для клонирования и первой загрузки mdBook понадобится авторизованный [GitHub CLI](https://cli.github.com/). Если репозиторий уже на диске, откройте его каталог `site` и начните с `npm ci`.

```sh
gh repo clone leocallidus/starr-keymapper
cd starr-keymapper/site
npm ci
bash scripts/mdbook.sh
npm run dev
```

Скрипт проверяет SHA-256 архива mdBook и кладёт программу в `.build/bin`. Этот шаг можно пропустить, если нужная версия уже в `PATH` или переменная `MDBOOK` указывает на исполняемый файл.

1. Откройте [локальную главную](http://localhost:4321/starr-keymapper/). Если Astro выбрал другой порт, добавьте `/starr-keymapper/` к адресу из терминала. В режиме разработки видна пометка предпросмотра. Данные о выпусках берутся из локальных файлов.
2. Нажмите **«Показать касание»**. Кнопка воспроизведения должна смениться кнопкой паузы. Перейдите к **«Быстрому старту»** и откройте главу про пробел.
3. Переключите язык книги. Проверьте, что открылась та же глава, и найдите в ней пример с настройками Android.

С установленными зависимостями сайт можно собирать без сети и без сеанса DroidLoom. После изменения книги перезапустите `npm run dev`. Остановить фоновый сервер можно командой `node_modules/.bin/astro dev stop`.

## Где вносить изменения

| Задача | Откройте | Что проверить |
| --- | --- | --- |
| Изменить главный экран или быстрый старт | [Главная страница](src/pages/%5Blang%5D/index.astro) | Оба языка, ширина 320 пикселей, переходы по клавише Tab |
| Изменить показ касания | [Example.astro](src/components/Example.astro) | Повтор, сброс, режим уменьшенного движения и вариант без JavaScript |
| Исправить определение языка или Linux | [platform.ts](src/lib/platform.ts) | Явный выбор языка, Android, запрет локального хранилища |
| Исправить главу | [Тексты на русском](book/ru/src/) и [на английском](book/en/src/) | Оглавление, поиск и переход между языками |
| Проверить пакет | [Каталог выпусков](content/releases/) и [проверка файлов](scripts/catalog.mjs) | Статус, архитектура, имя файла и SHA-256 |
| Изменить публикацию | [Проверки](../.github/workflows/site-check.yml) и [Pages](../.github/workflows/site-publish.yml) | Оба префикса адресов и содержимое `dist/version.json` |

### Режимы сборки

| Команда из `site` | Результат |
| --- | --- |
| `npm run dev` | Сервер разработки с локальным каталогом выпусков |
| `npm run check` | Проверка Astro, двух оглавлений и описаний снимков |
| `npm run build:fixture` | Статический сайт в `dist` с тестовыми данными, проверкой ссылок и ресурсов |
| `npm test` | Тесты каталога, языка и поиска. Перед запуском соберите `dist` |
| `npm run build` | Сборка для публикации с проверкой реальных выпусков через `gh` |
| `npm run preview` | Локальный просмотр последней сборки `dist` |

## Структура

- `src/pages` и `src/components` содержат страницы Astro с парными текстами. В `src/lib/platform.ts` живут правила определения языка и платформы. На входе без языка учитываются ручной выбор и порядок языков браузера.
- `book/ru/src` и `book/en/src` содержат исходники mdBook. `scripts/books.mjs` подставляет имена файлов выпуска, собирает обе книги и добавляет общее оформление, навигацию и локальный поиск.
- `media` хранит оригиналы, `public` содержит локальные шрифты, иконки и миниатюры, `content/screenshots.json` описывает кадры. Обложки README лежат в `screenshots`.
- `content/releases` содержит двуязычные заметки и утверждённые параметры выпусков. Тестовые ответы GitHub лежат в `tests/fixtures`. Временные файлы находятся в `.build`. Публикуется только `dist`.

## Перевод и новая глава

1. Выберите постоянный ID вида `editor/canvas`. Создайте два файла с одинаковым путём и расширением `.md`. Первая строка содержит заголовок первого уровня.
2. Добавьте ID и оба заголовка в `content/pages.json`, проверьте границы частей `from` и внесите ссылки в оба `SUMMARY.md` в том же порядке. Используйте относительные ссылки на главы, `SITE/#download` для сайта и `MEDIA/tap.png` для иллюстраций.
3. Проверьте переход на тот же раздел при смене языка. Добавьте запрос в `tests/search.test.mjs` и обновите ожидаемое количество глав в `tests/e2e/pages.spec.mjs`. После сборки проверьте обе выдачи.

## Обновление снимка

Снимайте чистое окно без личных данных и уведомлений. Для замены подписи исправьте текст внутри `![…]` в двух главах. Обновите PNG в `media/ru` и `media/en`. Снимки без языковой пары помещайте в `media/shared` с указанием языка в подписи. Версию источника укажите в `scripts/check.mjs`.

Для повторной съёмки панелей нужны Rust, зависимости сборки Arch, Noto, ImageMagick, Chromium из Playwright и распакованные чистые исходники DroidLoom 0.1.0-66. Из `site` выполните `bash scripts/frames.sh /path/to/droidloom`. Скрипт применяет патч к временной копии и запускает штатный отрисовщик. Плеер в демонстрации учебный. Для обновления только плеера выполните `node scripts/media.mjs`, для миниатюр — `bash scripts/thumbnails.sh`.

Проверьте положение выноски на кнопке и текст в обеих локалях. Выполните `node scripts/check.mjs --update`, затем `npm run check` и `npm run build:fixture`. Убедитесь, что в книге виден новый кадр и открывается оригинал.

Чтобы обновить снимки для README, остановите сервер разработки и выполните `npm run build`, затем `npm run preview`. Во втором терминале откройте каталог `site` и укажите адрес сервера предпросмотра. При необходимости подставьте порт из первого терминала.

```sh
PREVIEW=http://localhost:4321 node scripts/preview.mjs
```

Проверьте `.build/home-en.png` и `.build/home-ru.png`, затем скопируйте их в `screenshots`. Остановите фоновый предпросмотр командой `node_modules/.bin/astro preview stop`.

## Выпуск приложения

Код, Releases и Pages находятся в [одном репозитории](https://github.com/leocallidus/starr-keymapper). Для [выпуска v0.5.5-4](https://github.com/leocallidus/starr-keymapper/releases/tag/v0.5.5-4) опубликованы пакеты Arch, Debian, Fedora и AppImage. На сайте доступны [история изменений](https://leocallidus.github.io/starr-keymapper/ru/changelog/) и [контрольные суммы](https://leocallidus.github.io/starr-keymapper/ru/#download).

1. Согласуйте версию Cargo с `pkgver` и `pkgrel` в PKGBUILD. Из корня запустите `gh workflow run packages.yml --ref main`. Получите артефакт `linux-x86_64` командой `gh run download ID -n linux-x86_64` и проверьте `sha256sum -c SHA256SUMS` из каталога артефакта. Зафиксируйте SHA исходного коммита.
2. Проверьте каждую систему в графическом сеансе. Сохраните сведения об ОС, GTK, Wayland, паре DroidLoom и хеше. Пройдите установку, сохранение тапа, F8, потерю фокуса, обновление, несовместимую пару, откат и удаление. Для ограниченных испытаний подготовьте тег `vX.Y.Z-N-rc.K`, записи в `packaging/candidates` и черновик с четырьмя файлами. Запускайте `prerelease.yml` с этим тегом.
3. Для стабильного выпуска поставьте тег `vX.Y.Z-N` на проверенный исходный коммит. В `content/releases/<тег>` добавьте `notes.ru.md`, `notes.en.md` и `release-input.json` по образцу первого выпуска. Уберите `pilot`, перечислите `arch`, `deb`, `rpm` и `appimage` с точными именами, хешами, архитектурой и проверенными парами. Отправьте материалы в main.
4. Создайте `gh release create "$TAG" --verify-tag --draft`, прикрепите через `gh release upload` именно проверенные четыре файла. Запустите `gh workflow run release.yml --ref main -f tag="$TAG"`. Процесс проверяет соответствие тегу, готовит исходники, SHA256SUMS и release.json, публикует выпуск и вызывает Pages. Скачайте вложения в пустой каталог через `gh release download "$TAG"`, сверьте хеши и проверьте прямые ссылки.

После проверки новой версии DroidLoom с уже опубликованным Starr добавьте запись в `additionalChecks` в [release-input.json](content/releases/v0.5.5-4/release-input.json). Укажите одинаковую версию runtime и image в `version`, систему, сеанс и ключи проверенных пакетов. Сохраните исходные `packages` и вложения GitHub без изменений. Обновите таблицу совместимости в обеих версиях руководства.

## Сборка и публикация сайта

`npm run build` получает публичные выпуски через авторизованный `gh` и сверяет манифесты с содержимым репозитория и самими файлами. В `scripts/config.mjs` заданы `SITE_ORIGIN=https://leocallidus.github.io`, `SITE_BASE=/starr-keymapper/` и `RELEASE_REPO=leocallidus/starr-keymapper`. У префикса нужны оба слеша. `EXPECTED_TAG` останавливает публикацию при несовпадении активной версии.

Источник GitHub Pages — GitHub Actions. `site-check.yml` проверяет PR с правами чтения. `site-publish.yml` при изменении сайта в main или ручном запуске получает адрес из Pages, проверяет сборку и передаёт артефакт в окружение `github-pages`. Только заданию развёртывания нужны `pages: write` и `id-token: write`. Для чтения выпусков используется временный токен GitHub. `site-monitor.yml` ежедневно проверяет доступность и хеши.

## Проверка и восстановление

Запустите команды из корня репозитория. Дождитесь окончания браузерных тестов перед запуском предпросмотра.

```sh
cd site
node_modules/.bin/playwright install chromium firefox webkit
SITE_BASE=/ npm run build:fixture
npm run build:fixture
npm test
npm run test:e2e
npm run preview
```

Откройте `/starr-keymapper/ru/book/editor/canvas.html` напрямую, найдите «счетчик», смените язык и проверьте загрузки. Если стили пропали, сверьте `SITE_BASE` при сборке и просмотре. При ошибке Pages повторите `gh workflow run site-publish.yml --ref main -f expected="$TAG"`. Сравните `version.json` на сайте с коммитом сборки. Для отката верните изменения сайта через `git revert` и опубликуйте проверенную ревизию.

Для отзыва внесите в массив `content/withdrawals.json` объект с `tag`, необязательным `assetKey` и `reason` на языках `ru` и `en`. Проверьте отсутствие ссылки в истории и выбор предыдущего полного выпуска. Выпускайте исправленный файл под новой ревизией. Сохраняйте доступ к исходникам и контрольным суммам.

## Лицензии и вклад

Код Starr распространяется под GPL-3.0-or-later. Условия для Golos Text, Noto Sans Mono, Lucide, Shields.io и знаков дистрибутивов собраны в [лицензиях](public/licenses/credits.txt). Исправления присылайте для обеих локалей с результатом проверок. В [сообщении об ошибке](https://github.com/leocallidus/starr-keymapper/issues) указывайте путь страницы и браузер, удалив личные данные.
