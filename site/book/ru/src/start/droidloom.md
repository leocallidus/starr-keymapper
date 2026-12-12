# Подготовка DroidLoom

Проверьте, что Android открывается без Starr. Если DroidLoom уже настроен, перейдите сразу к проверке запуска. На снимке виден результат успешного чтения каталога после установки Starr.

![Каталог Android в Starr. В списке есть Settings с идентификатором com.android.settings.](MEDIA/apps.png)

## Установка среды
Из обычного терминала Wayland загрузите и прочитайте [официальный установщик](https://denialwm.github.io/droidloom/install.sh). Он добавляет репозиторий и обновляет пакеты системы. Сохраните работу. Проверьте условия доверия к репозиторию в [руководстве DroidLoom](https://github.com/denialwm/droidloom/blob/main/docs/INSTALL.md). Запускайте скрипт, только если принимаете изменения.

```sh
curl -fLO https://denialwm.github.io/droidloom/install.sh
less install.sh
sh install.sh
```

Для первого примера достаточно обычной поставки без Google Play. Программа может установить более новый выпуск. Сверьте пару с [требованиями](compatibility.md).

## Проверка запуска
В сеансе пользователя, без sudo, выполните по порядку:

```sh
droidloomctl start
droidloomctl status
droidloomctl applications
droidloomctl launch com.android.settings
```

При первом запуске подтвердите системный запрос настройки и дождитесь загрузки каталога. В отдельном окне должны появиться настройки Android. Проверьте обычный клик. Если окно не открылось, сначала устраните ошибку DroidLoom.
