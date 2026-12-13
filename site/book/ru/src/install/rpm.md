# Fedora 44 и .rpm

Для Fedora 44 (x86_64) проверены установка и удаление пакета в контейнере. Графический сеанс с Android требует отдельной проверки. Смотрите [статус выпуска](SITE/#pkg-rpm).

## Проверка окружения
Установите [DroidLoom](../start/droidloom.md), откройте Android Settings и проверьте версии в терминале.

```sh
rpm -q droidloom-runtime droidloom-image gtk4
```

Для установки нужны [совместимые версии runtime и image](../start/compatibility.md), Wayland и GTK 4.18 или новее. Если менеджер пакетов не видит одну из зависимостей, проверьте версию дистрибутива и подключение репозитория DroidLoom.

{{install-rpm}}

При переходе на другой формат сначала [сохраните профили](../maintenance/config.md). Удаление установленного пакета выполняет `sudo dnf remove starr-keymapper`. Затем [восстановите штатную службу](../maintenance/remove.md).
