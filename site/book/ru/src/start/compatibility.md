# Проверка системы

Starr работает в Linux на x86_64. Понадобятся Wayland, пользовательский сеанс systemd, GTK 4.18 или новее и работающий DroidLoom. Для первой установки DroidLoom оставьте не менее 20 ГиБ свободного места. Интерфейс проверен с оконным менеджером KWin из KDE.

## Проверьте окружение

Откройте терминал в графическом сеансе и выполните команды.

```sh
cat /etc/os-release
uname -m
echo "$XDG_SESSION_TYPE"
```

Найдите в выводе `x86_64` и `wayland`. Для проверки пакетов выберите команду своего дистрибутива. Это нужно и при использовании [AppImage](../install/appimage.md).

| Система | Как узнать версии пакетов | Версии runtime и image в DroidLoom |
|---|---|---|
| [Arch Linux](../install/arch.md) | `pacman -Q gtk4 droidloom-runtime droidloom-image` | 0.1.0-64 или 0.1.0-63 |
| [Debian 13](../install/deb.md) | `dpkg-query -W libgtk-4-1 droidloom-runtime droidloom-image` | 0.1.0-64 |
| [Fedora 44](../install/rpm.md) | `rpm -q gtk4 droidloom-runtime droidloom-image` | 0.1.0-64 |

Версии обоих компонентов должны совпадать. При запуске Starr проверяет и сами файлы. Если DroidLoom отсутствует, [установите его](droidloom.md). Для другой версии оставьте штатное управление и проверьте [историю выпусков](SITE/changelog/).

Ввод в Android проверен на Arch Linux. На Debian и Fedora проверены операции с пакетами и запуск окна настроек в изолированном сеансе Wayland. Перед настройкой управления убедитесь, что настройки Android открываются и реагируют на щелчок мыши.
