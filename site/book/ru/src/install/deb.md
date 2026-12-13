# Debian 13 и .deb

Для Debian 13 (amd64) проверены установка и удаление пакета в контейнере. Графический сеанс с Android требует отдельной проверки. Смотрите [статус выпуска](SITE/#pkg-deb).

## Проверка окружения
Установите [DroidLoom](../start/droidloom.md), откройте Android Settings и проверьте версии в терминале.

```sh
dpkg-query -W droidloom-runtime droidloom-image libgtk-4-1
```

Для установки нужны [совместимые версии runtime и image](../start/compatibility.md), Wayland и GTK 4.18 или новее. Если менеджер пакетов не видит одну из зависимостей, проверьте версию дистрибутива и подключение репозитория DroidLoom.

{{install-deb}}

При переходе на другой формат сначала [сохраните профили](../maintenance/config.md). Удаление установленного пакета выполняет `sudo apt remove starr-keymapper`. Затем [восстановите штатную службу](../maintenance/remove.md).
