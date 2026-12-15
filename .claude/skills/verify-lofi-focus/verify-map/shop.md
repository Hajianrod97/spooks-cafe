# Cafe shop

A user spends beans earned in focus blocks and to-dos on hats for Spook and decorations for the cafe, wears the hats, and places the decorations in spots around the cafe.

## Sub-features

- `shop-open`: the bean button (top right, `Shop, N beans`) opens the Cafe shop dialog. Last proven: never
- `shop-buy`: buying takes two clicks (Buy, then Confirm), deducts the price and marks the item Owned. Last proven: never
- `shop-broke`: with too few beans an item's Buy button is disabled and says how many more are needed. Last proven: never
- `shop-hat`: a bought hat goes on at once; clicking Spook opens a menu of owned hats plus No hat. Last proven: never
- `shop-decorate`: the brush button enters Decorate mode, where a spot's menu places an owned decoration. Last proven: never

## How to get to it (user POV)

- The round bean button next to the gear opens the shop (`Shop, 0 beans`); the shop has tabs Hats and Decor.
- Spook himself is a button (`Change Spook's hat`) once a hat is owned; a brush button (`Decorate the cafe`) appears once a decoration is owned.

## Driving it

Preconditions: the README baseline plus beans: `HOME=$PWD/.verify-run/home npm run db:grant-beans`, then `verify reload` (the button reads `Shop, 1000 beans`). `shop-broke` runs on the unseeded baseline, with 0 beans.

- **Open** (`shop-open`). `verify click --role button --name-has "Shop,"`, `verify wait --css "dialog[open]"`. The heading is `Cafe shop`, with tabs `Hats` (selected) and `Decor`, and rows `Beanie` / `Buy 60` and `Witch hat` / `Buy 200`.
- **Buy** (`shop-buy`). `verify click --role button --name-has "Buy 60"`: the button becomes `Confirm 60?`. `verify click --role button --name-has "Confirm"`: the row reads `Beanie · wearing` and `Owned`, the bean button reads `Shop, 940 beans`, and `verify sql "select amount, reason from bean_ledger where reason = 'purchase'"` shows `-60`, `select item_id from owned_items` lists `beanie`. Esc instead of Confirm cancels (nothing is spent).
- **Too poor** (`shop-broke`). With 0 beans, `verify snap --css "dialog[open]"` shows the Buy buttons `disabled`, their text ending `· 60 more` / `· 200 more`.
- **Hat** (`shop-hat`). After buying, close the shop (`verify click --role button --name Close`), then `verify click --role button --name "Change Spook's hat"`: a menu with `menuitemradio` `✓Beanie` and `No hat`. `verify click --role menuitemradio --name "No hat"` takes it off. `verify shot` shows Spook with and without the hat.
- **Decorate** (`shop-decorate`). Buy `Jack-o'-lantern` on the `Decor` tab (`verify click --role tab --name Decor`, `Buy 150`, `Confirm`). Close the shop, `verify click --role button --name "Decorate the cafe"`: `Done` appears and spots such as `Counter · left of Spook: empty` are listed. `verify click --role button --name-has "left of Spook"`, then `verify click --role menuitemradio --name-has "Jack"`: the spot reads `Counter · left of Spook: Jack-o'-lantern`. `verify click --role button --name Done`. `verify sql "select slot_id, item_id from placements"` shows `counter-left | pumpkin`.
- **Proof** (all). `shot` before and after each click, a `snap --css "dialog[open]"` of the shop, and the `bean_ledger`, `owned_items` and `placements` views.

## Gotchas

- Beans seeded by SQL need `verify reload` before the page shows them.
- Names carry counts and prices (`Shop, 940 beans`, `Buy 60`, `Confirm 60?`): use `--name-has`.
- The shop dialog is modal: close it before clicking the scene (Spook, the brush).
- Spot names include a middle dot (`Counter · left of Spook`): use `--name-has "left of Spook"`.
- Spots are per scene: Counter spots show on the Counter scene. The scene arrows are `Go to the street` / `Go to the tables`.
- Prices come from `src/cafe/shop.ts` (beanie 60, witch hat 200, jack-o'-lantern 150): if they change, update the numbers here.
