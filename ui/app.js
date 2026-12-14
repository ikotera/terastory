'use strict';
// terastory の画面（S0 の土台: 空の窓と、ステータスバーの右端の版の表示）。タイムラインは S2。
const invoke = window.__TAURI__.core.invoke;

async function main() {
  const t = await window.terastoryStrings;
  const info = await invoke('app_info');
  document.getElementById('empty').textContent = t('status.noStory');
  document.getElementById('status').textContent = t('status.ready');
  document.getElementById('version').textContent = 'v' + info.version;
  if (info.measure_launch_ms) {
    requestAnimationFrame(() => requestAnimationFrame(() => {
      invoke('log', { line: `first_paint since_launch_ms=${(Date.now() - info.measure_launch_ms).toFixed(1)} visibility=${document.visibilityState} version_shown=v${info.version}` });
    }));
  }
}
main().catch((e) => invoke('log', { line: 'error ' + String(e) }));
