# ui-pwa

Makes a site an installable app that keeps working offline: a web app manifest and a service worker written from the list of the site's files, and `pwa.js`, which registers the worker and offers each new version. Issue: [#352](https://github.com/openrattleorg/rattle/issues/352).

Set `STACK_OUT` first. Without it, `test.sh` builds into a new temporary folder, and `$STACK_OUT/ui_pwa` is not found.

```sh
export STACK_OUT="$PWD/out"
stack/test.sh ui-pwa                            # builds $STACK_OUT/ui_pwa too
cp stack/ui-pwa/pwa.js site/
$STACK_OUT/ui_pwa site "Notes" index.html index.html app.js pwa.js app.wasm
```

In the page:

```html
<link rel="manifest" href="manifest.webmanifest">
<script type="module">
  import { register } from "./pwa.js";
  register("./sw.js", (apply) => showUpdateButton(apply));
</script>
```

From code, set more than the defaults (standalone, opens `./`):

```rust
use ui_pwa::{write, Display, Icon, Manifest};
let mut app = Manifest::new("Notes");
app.theme_color = Some("#1f6feb".into());
app.icons.push(Icon { src: "icon-192.png".into(), sizes: "192x192".into(), kind: "image/png".into() });
write(Path::new("site"), &app, "index.html", &["index.html", "app.js", "pwa.js", "icon-192.png"])?;
```

Set `app.one_window = true` to have a link that opens the installed app go to its open window, which hears of it through [`ui_web::opened`](../ui-web/README.md#links-that-open-the-app). A browser that does not know the setting opens a window as it likes.

Set `app.schemes = vec!["web+notes".into()]`, or `--scheme web+notes` on the command line, to have links such as `web+notes://blog/42` open the installed app. A site's own scheme is `web+` and then lowercase letters, or browsers ignore it; another one is `BadScheme`, and nothing is written. Such a link opens `/open?link=...` with the link in it, and [`AppLinks`](../ui-state/README.md#links-that-open-the-app) goes to the page it names, so the manifest belongs at the root of the site and the server answers `/open` with the app's HTML.

| The worker | Why |
|---|---|
| Caches every listed file and the manifest when it installs, bypassing the HTTP cache | An install never keeps a stale copy |
| Answers same-origin `GET`s from its cache first, everything else from the network | Other origins and writes never come from a cache |
| Answers a page asked for by its folder (`/` for `index.html`) or with a query (`/?from=mail`) from its cache too | The address people use shows the page and the scripts of one version, and works offline |
| Gives a page without the redirect it came by, where the host sends `/index.html` on to `/` | A browser refuses a redirected answer from a worker for a page |
| Finds a kept file also where the host sends `Vary: Origin` or the like | A file is the same whichever headers ask for it |
| Gives a navigation it cannot fetch the shell page | A link opened offline still shows the app |
| Is named by a digest of every file's name and bytes, each with its length | Any change, and only a change, makes a new version |
| Deletes only older `ui-pwa2-` caches for its own scope when it takes over | Other apps' caches (including legacy `ui-pwa-` ones) are left alone, and legacy activators cannot delete this worker's cache |
| Shows every push message as a notification, whatever is in it | A browser ends the subscription of a site that stays silent |
| Opens the address in the message at a click, or brings it to the front, if it is on the app's own origin, and the app's first page if not | A message cannot name another site. Where that page itself leads, such as by a redirect, is the app's matter |
| Waits until `apply()` is called, then the page reloads once | An update never interrupts what the user is doing |

`write` makes `manifest.webmanifest` itself, so it need not be among the files. If it is, the one that is written counts, not one that lies there already.

A kept page is shown until the update is applied, also at `/` and with any query. So don't list a page that your server makes anew for each visit.

A path that is empty, absolute, climbs with `..`, or needs escaping in a URL is refused, and nothing is written. Each file is written beside its place and then moved there, so a host never serves half a worker.

The page subscribes with [`ui_web::push`](../ui-web/README.md#push-messages) and the server sends with [`web-push`](../web-push/README.md), whose `Notice` is what the worker reads.

## Run the tests

```sh
stack/test.sh ui-pwa             # one test runs the worker in Node.js, and fails without it
python3 stack/ui-pwa/test.py     # installs it in headless Chrome, goes offline, updates it
stack/controls.py ui-pwa
```
