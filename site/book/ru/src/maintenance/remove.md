# Удалить Starr

Верните обычное управление DroidLoom. Сначала [сохраните профили](config.md), закройте редактор и сохраните работу в Android. Перезапуск закроет окна приложений.

## Удалить интеграцию
В терминале выполните только строку своего формата. Для AppImage перейдите в каталог файла и замените имя на своё.

| Установка | Команда |
|---|---|
| Arch | `sudo pacman -R starr-keymapper` |
| Debian | `sudo apt remove starr-keymapper` |
| Fedora | `sudo dnf remove starr-keymapper` |
| AppImage | `./Starr.AppImage --disconnect` |

Проверьте список удаления. Если он включает DroidLoom, отмените операцию. После успешного отключения AppImage можно удалить сам файл. Настройки пользователя остаются на диске.

## Проверить службу
От своего пользователя из любого каталога выполните

```sh
systemctl --user daemon-reload
systemctl --user cat droidloom.service
```

Убедитесь, что итоговый `ExecStart` указывает на `/usr/bin/droidloom-wayland`. Если остались другие дополнения, разберитесь, какой установщик их создал. После проверки выполните `systemctl --user restart droidloom.service` и нажмите мышью на пункт в настройках Android. Чтобы вернуть Starr, [установите его заново](../install/choose.md).
