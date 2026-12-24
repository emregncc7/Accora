'use strict'
// The window a first command in a new folder opens: which accounts, and what they may do.
const {invoke} = window.__TAURI__.core
const esc = value => String(value ?? '').replace(/[&<>"']/g, ch => `&#${ch.charCodeAt()};`)
const all = selector => [...document.querySelectorAll(selector)]
invoke('asked').then(q=>{
  const lang=Object.hasOwn(languages,q.language)?q.language:'tr'
  const tr=(turkish,english)=>lang==='tr'?turkish:translate(english,lang)
  const levels=[
    ['read',tr('Yalnızca okusun','Read only'),tr('Dosyaları okur, soruları yanıtlar.','Reads the files and answers questions.')],
    ['write',tr('Dosya yazsın','Write files'),tr('Bu klasörde dosya oluşturur ve düzenler.','Creates and edits files in this folder.')],
    ['full',tr('Dosya yazsın ve komut çalıştırsın','Write files and run commands'),tr('Paket kurma dahil.','Includes installing packages.')]]
  document.documentElement.lang=lang
  document.body.innerHTML=`
    <header><h1>${tr('Bu projede hangi hesaplar çalışsın?','Which accounts may work in this project?')}</h1><p class="muted">${esc(q.path)}</p></header>
    <section class="panel" id="accounts">
      <div class="spread"><b>${tr('Hesaplar','Accounts')}</b><button class="ghost" id="every">${tr('Tümünü seç','Select all')}</button></div>
      ${q.profiles.map(p=>`<label class="field"><span class="grow truncate">${esc(p.name)} <small>${esc(p.provider)}${p.week==null?'':` · ${tr('Haftalık','Weekly')} ${lang==='tr'?'%'+p.week:p.week+'%'}`}${p.edit?'':`<span class="limited"> · ${tr('yalnızca yeni dosya','new files only')}</span>`}</small></span><input type="checkbox" value="${p.id}" ${p.on?'checked':''}></label>`).join('')}
    </section>
    <section class="panel" id="levels"><b>${tr('Ne yapabilsinler?','What may they do?')}</b>
      ${levels.map(([id,name,note])=>`<label class="level"><input type="radio" name="level" value="${id}" ${id===q.level?'checked':''}><span>${name}<small>${note}</small></span></label>`).join('')}
    </section>
    <footer><small>${tr('Seçmediğin hesaplar bu projede görünmez. Sonradan projenin izinlerinden değiştirebilirsin.','Accounts you leave out stay hidden in this project. You can change this later in the project’s permissions.')}</small>
      <div class="actions"><button id="no">${tr('Vazgeç','Cancel')}</button><button id="yes" class="primary" disabled>${tr('Onayla','Approve')}</button></div></footer>`
  const boxes=all('#accounts input')
  const paint=()=>{
    document.getElementById('yes').disabled=!boxes.some(b=>b.checked)
    const read=document.querySelector('[name=level]:checked').value==='read'
    all('.limited').forEach(el=>el.hidden=read)
  }
  document.body.addEventListener('change',paint)
  document.getElementById('every').onclick=()=>{const on=boxes.some(b=>!b.checked);boxes.forEach(b=>b.checked=on);paint()}
  document.getElementById('no').onclick=()=>invoke('answer',{choice:null})
  document.getElementById('yes').onclick=()=>invoke('answer',{choice:{
    profiles:boxes.filter(b=>b.checked).map(b=>+b.value),level:document.querySelector('[name=level]:checked').value}})
  paint()
})
