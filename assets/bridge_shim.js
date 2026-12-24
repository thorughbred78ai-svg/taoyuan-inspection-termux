/* Termux 版橋接層：以本機 HTTP API 模擬 Android App 的 window.AndroidBridge。
   由 Rust 伺服器在提供頁面時注入，__TOKEN__ 於每次啟動隨機產生。 */
(function(){
  var T='__TOKEN__';
  function post(path, body){
    return fetch(path,{method:'POST',headers:{'X-Token':T,'Content-Type':'text/plain;charset=utf-8'},body:body});
  }
  function note(msg){ try{ if(typeof window.toast==='function') window.toast(msg); }catch(e){} }
  function save(b64,name,share){
    post('/api/save?share='+(share?'1':'0')+'&name='+encodeURIComponent(name),b64)
      .then(function(r){ return r.json().catch(function(){return {ok:false,error:'回應格式錯誤'};}); })
      .then(function(j){
        if(j && j.ok){ note('已儲存：'+j.path); }
        else{ note('儲存失敗：'+((j&&j.error)||'未知錯誤')); }
      })
      .catch(function(e){ note('儲存失敗：'+e); });
  }
  window.AndroidBridge={
    saveAutosave:function(json){ post('/api/autosave',json).catch(function(){}); },
    loadAutosave:function(){
      try{
        var x=new XMLHttpRequest();
        x.open('GET','/api/autosave',false);
        x.setRequestHeader('X-Token',T);
        x.send();
        return x.status===200?x.responseText:'';
      }catch(e){ return ''; }
    },
    saveFile:function(b64,name,mime){ save(b64,name,false); },
    saveAndShareFile:function(b64,name,mime){ save(b64,name,true); },
    exitApp:function(){
      post('/api/exit','').catch(function(){}).then(function(){
        document.body.innerHTML='<div style="padding:40px 20px;text-align:center;font-family:sans-serif">已退出。<br>本機服務已停止，可關閉此分頁。</div>';
        try{ window.close(); }catch(e){}
      });
    }
  };
})();
