# Сайт Starr Keymapper

[English](README.en.md) · [Русская версия](https://leocallidus.github.io/starr-keymapper/ru/) · [English site](https://leocallidus.github.io/starr-keymapper/en/) · [Книга](https://leocallidus.github.io/starr-keymapper/ru/book/) · [Что нового](https://leocallidus.github.io/starr-keymapper/ru/changelog/)

![Клавиша «Пробел» над кнопкой воспроизведения в редакторе Starr](screenshots/home-ru.png)

## Быстрый запуск

Сборка проверена на Linux x86_64 с Node.js 26.15.0, npm 12.2.3 и mdBook 0.5.4. Из корня клона выполните следующие команды. Для однократной загрузки mdBook нужен GitHub CLI. Скрипт проверяет SHA-256 архива. Если mdBook этой версии уже в PATH, загрузку можно пропустить. Путь к другой установке задаётся переменной `MDBOOK`.

```sh
cd site
npm ci
bash scripts/mdbook.sh
npm run check
npm run build:fixture
npm test
npm run dev
```

Откройте [локальную главную](http://127.0.0.1:4321/starr-keymapper/). На тестовой версии видна пометка предпросмотра. Смените язык и откройте руководство. Автономная сборка после установки зависимостей использует сохранённый каталог. DroidLoom и доступ к репозиторию для неё не нужны. При изменении книги перезапустите `npm run dev`. Остановить фоновый сервер Astro можно командой `node_modules/.bin/astro dev stop`.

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

Для повторной съёмки панелей нужны Rust, зависимости сборки Arch, Noto, ImageMagick, Chromium из Playwright и распакованные чистые исходники DroidLoom 0.1.0-64. Из `site` выполните `bash scripts/frames.sh /path/to/droidloom`. Скрипт применяет патч к временной копии и запускает штатный отрисовщик. Плеер в демонстрации учебный. Для обновления только плеера выполните `node scripts/media.mjs`, для миниатюр — `bash scripts/thumbnails.sh`.

Проверьте положение выноски на кнопке и текст в обеих локалях. Выполните `node scripts/check.mjs --update`, затем `npm run check` и `npm run build:fixture`. Убедитесь, что в книге виден новый кадр и открывается оригинал. Для README запустите `node scripts/preview.mjs` при работающем предпросмотре производственной сборки и скопируйте проверенные `.build/home-*.png` в `screenshots`.

## Выпуск приложения

Один публичный [репозиторий](https://github.com/leocallidus/starr-keymapper) обслуживает код, Releases и Pages. Текущий стабильный выпуск `v0.4.1-1` проверен на Arch. [Четыре тестовых файла](https://github.com/leocallidus/starr-keymapper/releases/tag/v0.4.1-2-rc.1) доступны отдельно. GitHub помечает их как предварительные. На главную они не попадают.

1. Согласуйте версию Cargo с `pkgver` и `pkgrel` в PKGBUILD. Из корня запустите `gh workflow run packages.yml --ref main`. Получите артефакт `linux-x86_64` командой `gh run download ID -n linux-x86_64` и проверьте `sha256sum -c SHA256SUMS` из каталога артефакта. Зафиксируйте SHA исходного коммита.
2. Проверьте каждую систему в графическом сеансе. Сохраните сведения об ОС, GTK, Wayland, паре DroidLoom и хеше. Пройдите установку, сохранение тапа, F8, потерю фокуса, обновление, несовместимую пару, откат и удаление. Для ограниченных испытаний подготовьте тег `vX.Y.Z-N-rc.K`, записи в `packaging/candidates` и черновик с четырьмя файлами. Запускайте `prerelease.yml` с этим тегом.
3. Для стабильного выпуска поставьте тег `vX.Y.Z-N` на проверенный исходный коммит. В `content/releases/<тег>` добавьте `notes.ru.md`, `notes.en.md` и `release-input.json` по образцу первого выпуска. Уберите `pilot`, перечислите `arch`, `deb`, `rpm` и `appimage` с точными именами, хешами, архитектурой и проверенными парами. Отправьте материалы в main.
4. Создайте `gh release create "$TAG" --verify-tag --draft`, прикрепите через `gh release upload` именно проверенные четыре файла. Запустите `gh workflow run release.yml --ref main -f tag="$TAG"`. Процесс проверяет соответствие тегу, готовит исходники, SHA256SUMS и release.json, публикует выпуск и вызывает Pages. Скачайте вложения в пустой каталог через `gh release download "$TAG"`, сверьте хеши и проверьте прямые ссылки.

## Сборка и публикация сайта

`npm run build` получает публичные выпуски через авторизованный `gh` и сверяет манифесты с содержимым репозитория и самими файлами. В `scripts/config.mjs` заданы `SITE_ORIGIN=https://leocallidus.github.io`, `SITE_BASE=/starr-keymapper/` и `RELEASE_REPO=leocallidus/starr-keymapper`. У префикса нужны оба слеша. `EXPECTED_TAG` останавливает публикацию при несовпадении активной версии.

Источник GitHub Pages — GitHub Actions. `site-check.yml` проверяет PR с правами чтения. `site-publish.yml` при изменении сайта в main или ручном запуске получает адрес из Pages, проверяет сборку и передаёт артефакт в окружение `github-pages`. Только заданию развёртывания нужны `pages: write` и `id-token: write`. Для чтения выпусков используется временный токен GitHub. `site-monitor.yml` ежедневно проверяет доступность и хеши.

## Проверка и восстановление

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

Код Starr распространяется под GPL-3.0-or-later. Условия для Golos Text, Noto Sans Mono, Lucide и знаков дистрибутивов собраны в [лицензиях](public/licenses/credits.txt). Исправления присылайте для обеих локалей с результатом проверок. В [сообщении об ошибке](https://github.com/leocallidus/starr-keymapper/issues) указывайте путь страницы и браузер, удалив личные данные.
