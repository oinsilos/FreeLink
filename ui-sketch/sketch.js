/* FreeLink 界面草图 · 画框骨架注入（无依赖，file:// 可直接运行）
   作用：让每个画框只写内容，底部 Tab / 侧栏导航 / 顶部状态条由本脚本按 data-* 生成，保证全站一致。 */
(function () {
  var TABS = [['dev', '设备', 'i-dev'], ['sess', '会话', 'i-sess'], ['task', '任务', 'i-task'], ['voice', '语音', 'i-mic'], ['file', '文件', 'i-file']];
  var NAV = [['dev', '设备'], ['sess', '会话'], ['task', '任务'], ['voice', '语音'], ['file', '文件'], ['set', '设置']];
  var LINK = { direct: '直连 · 局域网', p2p: '直连 · 打洞', relay: '中继 · Hub' };
  var ENGINE = { ready: '语音引擎 · 就绪', off: '语音引擎 · 未就绪', none: '语音引擎 · 未安装' };

  function each(sel, fn) { Array.prototype.forEach.call(document.querySelectorAll(sel), fn); }

  each('.p-tabs', function (el) {
    var on = el.getAttribute('data-on') || '';
    el.innerHTML = TABS.map(function (t) {
      return '<div class="p-tab' + (t[0] === on ? ' on' : '') + '"><span class="ico ' + t[2] + '"></span>' + t[1] + '</div>';
    }).join('');
  });

  each('.w-side[data-on]', function (el) {
    var on = el.getAttribute('data-on') || '';
    var html = NAV.map(function (n) {
      return '<div class="side-i' + (n[0] === on ? ' on' : '') + '"><span class="ico"></span>' + n[1] + '</div>';
    }).join('');
    el.innerHTML = html + '<div class="sp"></div><div class="xs dim">托盘常驻 · 在线</div>';
  });

  each('.w-top[data-link]', function (el) {
    var link = el.getAttribute('data-link') || 'direct';
    var eng = el.getAttribute('data-engine') || 'ready';
    var hub = el.getAttribute('data-hub') || 'off';
    el.innerHTML =
      '<span class="dot ok"></span><span>在线</span>' +
      '<span class="chip">本机 ID <b class="mono">7C1E-90AA</b></span>' +
      '<span class="chip ' + (link === 'relay' ? 'warn' : 'ok') + '">' + (LINK[link] || LINK.direct) + '</span>' +
      '<span class="chip ' + (eng === 'ready' ? 'ok' : 'warn') + '">' + (ENGINE[eng] || ENGINE.ready) + '</span>' +
      (hub === 'on' ? '<span class="chip">Hub · 已连接</span>' : '') +
      '<span class="grow"></span><span class="chip">通知</span>';
  });
})();
