'use strict';
// 画面の文言の辞書の入口。正本は strings/en.json の1か所で、Rust（crates/terastory-app/src/strings.rs）が
// 実行ファイルに埋め込み、画面へは IPC で渡す（ネイティブの窓の題・メニューと同じ表を使う）。
// t(key) は辞書の文言を返し、無いキーはキーそのものを返す。
window.terastoryStrings = (async () => {
  const table = await window.__TAURI__.core.invoke('strings');
  return (key) => (Object.prototype.hasOwnProperty.call(table, key) ? table[key] : key);
})();
