## Test builds · Сборки для проверки

**For testing only.** The current stable release is [0.4.1-1 for Arch Linux](https://github.com/leocallidus/starr-keymapper/releases/tag/v0.4.1-1).

The installer now checks the installed DroidLoom pair via pacman, dpkg or RPM. The presenter can locate system fonts outside Arch. The AppImage has a user service integration and requires compatible host libraries. Tested package transactions on Arch, Debian 13 and Fedora 44. Full KDE Wayland and Android input tests remain pending for this revision.

**Только для испытаний.** Стабильная версия для Arch Linux доступна по ссылке выше.

Проверка DroidLoom учитывает pacman, dpkg и RPM. Presenter умеет находить шрифты вне Arch. AppImage подключается к пользовательской службе и требует совместимых библиотек системы. Проверены операции с пакетами в Arch, Debian 13 и Fedora 44. Ввод в Android и полный сценарий в KDE Wayland этой ревизии ещё предстоит проверить.

### x86_64 · DroidLoom runtime + image 0.1.0-64

Verify the selected file against SHA256SUMS. Save Android work before restarting DroidLoom. Use one format at a time. For AppImage run `--check`, then `--connect`. Use `--disconnect` before removing it.

Сверьте файл с SHA256SUMS. Сохраните работу в Android перед перезапуском DroidLoom. Устанавливайте только один формат. Для AppImage сначала выполните `--check`, затем `--connect`. Перед удалением выполните `--disconnect`.

```sh
systemctl --user daemon-reload
systemctl --user restart droidloom.service
```
