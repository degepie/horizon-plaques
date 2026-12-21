# Horizon Plaques

[![Horizon compatibility](https://github.com/degepie/horizon-plaques/actions/workflows/compat.yml/badge.svg)](https://github.com/degepie/horizon-plaques/actions/workflows/compat.yml)
![pinned Horizon](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fdegepie%2Fhorizon-plaques%2Fbadges%2Fpinned.json)
![Horizon release](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fdegepie%2Fhorizon-plaques%2Fbadges%2Frelease.json)
![Horizon nightly](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fdegepie%2Fhorizon-plaques%2Fbadges%2Fnightly.json)

[English](README.md) · Русский

Нативный мод для [Horizon](https://github.com/horizon-rust/horizon), клиента Minecraft на Rust. Он показывает
уведомления о достижениях (задача, цель, испытание) табличками вверху экрана, с сиянием и звуком, в духе
Fabric-мода *Advancement Plaques*. Ещё он проверяет условия достижений, которые Horizon пока не проверяет, чтобы
датапаки вроде BlazeandCave's Advancements Pack выдавали то, что должны, и только это.

Мод неофициальный и не связан ни с Horizon, ни с автором Fabric-мода, ни с BACAP.

## Что он делает

**Таблички.** Для достижений-задач, целей и испытаний — табличка с иконкой и названием, которая
вспыхивает вверху экрана под белым сиянием (у испытания — лучистым) и уходит, у каждого вида свой звук.
Уведомления о рецептах и прочие остаются как были.

- Настройки читаются из `config/advancementplaques.toml` — тот же файл и те же ключи, что у Fabric-мода.
- Наборы ресурсов для Fabric-мода работают: текстуры `advancementplaques:gui/plaques` и
  `advancementplaques:gui/plaqueeffect` и звуки `advancementplaques:ui.toast.*` важнее собственных.

**Условия достижений.** Эти условия Horizon принимает, но считает выполненными (и достижения даются слишком
легко) или невыполнимыми (и их не получить). Мод их проверяет:

- Предикаты предмета на зелье, отделку брони, содержимое мешка и контейнера, фейерверки и `custom_data`
  (с типами чисел), а также компоненты,
  которые есть у предмета по умолчанию (инструмент обычного козьего рога), — для `inventory_changed`,
  `consume_item`, `using_item`, `player_interacted_with_entity` и снаряжения игрока.
- Вагонетка, в которой едет игрок, как его `vehicle`.
- Теги таблиц добычи (`"loot_tables": "#namespace:tag"`) из датапаков мира.
- Условие `player` у `placed_block` и `item_used_on_block`.

То, что добавляли прежние версии мода, Horizon теперь проверяет сам: хранимые чары, имена, краску,
`movement` игрока и `variant` попугая.

С BlazeandCave's Advancements Pack это чинит достижения, которые даются не за тот предмет, и достижения за
добычу и копьё в вагонетке, которые получить нельзя.

## Совместимость

Нативный мод меняет код самого Horizon, поэтому сборка мода работает только с той сборкой Horizon, к которой она
привязана (`[native] horizon` в `horizon-mod.toml`). Версия 0.4.1 сделана для Nightly от 20 декабря 2026
(`c666da0`). Minecraft 26.3, клиент.

Значки вверху — результат [проверки](.github/workflows/compat.yml), которая идёт на каждый push и раз в день.
Она собирает мод так же, как лаунчер собирает его у игрока (миксины применяются к коду Horizon, мод
компилируется под готовую игру), для трёх сборок Horizon: той, к которой мод привязан, новейшего релиза и
новейшей Nightly. Для более новой сборки она сначала перепривязывает копию мода, так что «compatible» значит,
что этой версии нужно только сдвинуть привязку, а «incompatible» называет, что сломалось. В сводке каждого
запуска перечислены сборки и первые ошибки. Проверка смотрит, что мод собирается; в игру она не играет. Чтобы
подготовить сборку, она скачивает клиент Minecraft и библиотеки с публичных серверов Mojang; ничего из них не
хранится и не публикуется.

## Установка

Скачайте `hplaques.hmod` из [релизов](../../releases), добавьте его на странице модов в лаунчере (или положите в
папку нативных модов Horizon, `horizon-native-mods`) и соберите. Лаунчер скомпилирует мод под вашу сборку Horizon
у вас на компьютере.

## Играйте с BACAP (очень советуем)

Лучше всего мод раскрывается с [BlazeandCave's Advancements Pack](https://modrinth.com/datapack/blazeandcaves-advancements-pack)
(BACAP): около 1300 дополнительных достижений, так что таблички появляются постоянно, и многое из того, что мод
проверяет, нужно именно для того, чтобы достижения BACAP выдавались правильно. BACAP — датапак, поэтому он
ставится в каждый мир, а не в инстанс: в мире без него только собственные достижения Minecraft.

1. Установите Horizon Plaques (выше).
2. Добавьте BACAP в мир, в терминале:

   ```
   horizon-launcher mods install blazeandcaves-advancements-pack --world "Мой мир"
   ```

   `--world` принимает название мира или его папку; для инстанса, который не выбран, добавьте
   `--instance <имя>`. Или скачайте архив с [Modrinth](https://modrinth.com/datapack/blazeandcaves-advancements-pack)
   и положите его, не распаковывая, в папку `datapacks` мира (`saves/<мир>/datapacks/`; основной инстанс
   Horizon держит миры в `~/.local/share/horizon/saves` на Linux). Новому миру он тоже нужен: добавьте его,
   когда мир создан.
3. Чтобы названия BACAP были на русском, поставьте его
   [языковой пак](https://modrinth.com/resourcepack/bacap-language-pack):

   ```
   horizon-launcher mods install bacap-language-pack --everything
   ```

   `--everything` нужен потому, что его новейшая версия сделана для Minecraft 26.2; с 26.3 он работает. Если он
   выключен, включите его в «Настройки → Наборы ресурсов».
4. Откройте мир: игра включит датапак при загрузке.

BACAP 1.21.1 сделан для Minecraft 26.3. Пара десятков его достижений пока опирается на то, чего Horizon ещё не
умеет, и их не получить. BACAP не входит в этот репозиторий: он распространяется его авторами на их условиях.

## Сборка

Мод — плоский проект нативного мода (`horizon-mod.toml`, `Cargo.toml`, `src/`, `assets/`). Инструментами модов
Horizon: `cargo horizon-mod build` пишет `target/horizon-mod/hplaques.hmod`, когда для привязанной сборки есть
подписанный SDK; `horizon-launcher native-build <папка> --instance <инстанс>` компилирует его в инстанс.

## Лицензия

[LGPL-3.0-or-later](LICENSE) (вместе с [GPL-3.0](COPYING), на которой она основана), как у Horizon: части `src/`
повторяют код самого Horizon. Текстуры табличек — оригинальная работа.
Звук задачи сделан для мода с помощью GPT-6; звук цели — «Ability Learn» от Joth, CC0 (см.
[CREDITS.txt](CREDITS.txt)).
