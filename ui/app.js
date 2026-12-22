
'use strict'
const $ = id => document.getElementById(id)
const esc = value => String(value ?? '').replace(/[&<>"']/g, ch => ({
  '&':'&amp;', '<':'&lt;', '>':'&gt;', '"':'&quot;', "'":'&#39;'
})[ch])
const unix = () => Math.floor(Date.now()/1000)
const brands = ['Codex','Claude','Gemini','DeepSeek','LMStudio']
const colors = {Codex:'#64efd0', Claude:'#ff9969', DeepSeek:'#63c2ff', Gemini:'#c894ff', LMStudio:'#a6e37d', Desktop:'#ff9969'}
// API providers have no local tool: direct text questions and edits to listed files only.
const apiOnly = name => ['DeepSeek','LMStudio'].includes(name)
const brandName = name => ({Desktop:'Claude Desktop',LMStudio:'LM Studio'})[name] || name
const paths = {
  grid:'M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z',
  people:'M15 20v-2a5 5 0 0 0-5-5H7a5 5 0 0 0-5 5v2M12 7a3.5 3.5 0 1 1-7 0 3.5 3.5 0 0 1 7 0M16 4a3 3 0 0 1 0 6M18 14q4 1 4 6',
  gear:'M4 6h16M4 12h16M4 18h16M9 4v4M16 10v4M8 16v4',
  chart:'M3 20h18M6 20v-6M11 20V5M16 20v-9M21 20V9',
  plus:'M4 12h16M12 4v16', close:'M5 5l14 14M19 5 5 19',
  folder:'M2 6q0-2 2-2h6l2 3h8q2 0 2 2v9q0 2-2 2H4q-2 0-2-2z',
  search:'M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0M15 15l6 6',
  refresh:'M20 10a8 8 0 1 0-.8 6M20 4v6h-6',
  term:'M4 5l7 7-7 7M13 19h8', send:'M12 21V4M5 11l7-7 7 7',
  Codex:'M12 2l8.7 5v10L12 22l-8.7-5V7z M3.3 7l8.7 5 8.7-5M12 12v10',
  Claude:'M12 2v20M2 12h20M5 5l14 14M5 19 19 5M8 3l8 18M3 8l18 8M8 21l8-18M3 16l18-8',
  Gemini:'M12 2Q11 11 2 12q9 1 10 10 1-9 10-10Q13 11 12 2Z',
  DeepSeek:'M2 8q4 12 15 3l5-5-1 5 1 4-5-2Q9 25 2 8z',
  LMStudio:'M6 6h12v12H6z M10 10h4v4h-4z M9 2v4M15 2v4M9 18v4M15 18v4M2 9h4M2 15h4M18 9h4M18 15h4'
}
const icon = key => `<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="${paths[key]}"/></svg>`
const provider = name => `<span class="provider" style="--tone:${colors[name]}">${icon(name==='Desktop'?'Claude':name)}${esc(brandName(name))}</span>`
const options = (pairs, selected) => pairs.map(([id,name]) =>
  `<option value="${esc(id)}" ${String(id)===String(selected)?'selected':''}>${esc(name)}</option>`).join('')
const checked = v => v?'checked':''
const disabled = v => v?'disabled':''
const input = (id, label, value='', placeholder='') => `<label class="stack">${label}<input id="${id}" maxlength="60" value="${esc(value)}" placeholder="${esc(placeholder)}"></label>`
const pick = (id,label,pairs,selected) => `<label class="stack">${label}<select id="${id}">${options(pairs,selected)}</select></label>`
const toggle = (id,label,value) => `<label class="field"><span>${label}</span><input id="${id}" type="checkbox" ${checked(value)}></label>`
const heading = (title,actions='') => `<div class="spread head"><h1>${esc(title)}</h1><div class="actions">${actions}</div></div>`
const addProfile = () => `<button class="primary" data-action="add">${icon('plus')} ${tr('Profil ekle','Add profile')}</button>`
const demoButton = () => `<button data-action="demo">${tr('12 profillik önizleme','Preview 12 profiles')}</button>`
const short = Object.fromEntries(Object.keys(languages).map(lang=>[lang,new Intl.NumberFormat(lang,{notation:'compact',maximumFractionDigits:1})]))
const tokens = n => n==null?'—':short[locale()].format(n)
const active = r => ['running','stopping'].includes(r.state)
let state, cfg, page='home', pid=0, demo=false, art, toastTimer
let selected=0, roleIndex=-1, model='', tab='chat', quickMode=false
let managerId=0, review='auto'
const locale=()=>Object.hasOwn(languages,cfg?.language)?cfg.language:'tr'
const tr=(turkish,english)=>locale()==='tr'?turkish:translate(english,locale())
const profile = id => cfg.profiles.find(p=>p.id===+id)
const project = () => cfg.projects.find(p=>p.id===pid)
function allowed(id){
  const list=cfg.profiles.filter(p=>!p.project||p.project===id)
  const grants=cfg.projects.find(q=>q.id===id)?.grants
  if(!grants)return list
  return list.filter(p=>grants[p.id]&&permissions(p).read&&grantable(p)).map(p=>({...p,
    access:{read:true,edit:grants[p.id].edit&&permissions(p).edit,create:grants[p.id].create,terminal:false}}))
}
const choices = ps => ps.map(p=>[p.id,`${p.name} · ${brandName(p.provider)}`])
const dialogs = $('modal')
const chats = new Map()

// Keep the explanation reachable even when the action itself cannot take focus.
function explain(control, text, error=control.disabled){
  const key='tip-'+(control.id||control.dataset.action)
  let group=control.parentElement
  if(!group.classList.contains('assisted')){
    group=document.createElement('span')
    group.className='assisted'
    control.replaceWith(group)
    group.append(control)
  }
  group.querySelectorAll('.help-mark,.help-tip').forEach(el=>el.remove())
  control.removeAttribute('aria-describedby')
  if(!text){
    group.onmouseenter=group.onmouseleave=null
    return
  }
  control.setAttribute('aria-describedby',key)
  group.insertAdjacentHTML('beforeend',`
    <button type="button" class="help-mark ${error?'warning':''}" aria-label="${error?tr('İşlem neden kullanılamıyor?','Why is this action unavailable?'):tr('Daha fazla bilgi','More information')}" aria-describedby="${key}">${error?'!':'?'}</button>
    <span role="tooltip" class="help-tip" id="${key}" hidden>${esc(text)}</span>`)
  const tip=group.lastElementChild, mark=tip.previousElementSibling
  const show=()=>showTip(mark,tip)
  mark.onfocus=mark.onclick=show
  mark.onblur=()=>tip.hidden=true
  mark.onmouseenter=show
  group.onmouseenter=()=>{if(control.disabled)show()}
  group.onmouseleave=()=>{if(!mark.matches(':focus-visible'))tip.hidden=true}
}
function showTip(mark,tip){
  document.querySelectorAll('.help-tip:not([hidden])').forEach(el=>el.hidden=true)
  const rect=mark.getBoundingClientRect()
  tip.hidden=false
  const left=Math.min(innerWidth-tip.offsetWidth-12,rect.left+rect.width/2-tip.offsetWidth/2)
  tip.style.left=Math.max(12,left)+'px'
  tip.style.top=(rect.top>tip.offsetHeight+16?rect.top-tip.offsetHeight-8:rect.bottom+8)+'px'
}
function hideHelp(event){
  const tip=document.querySelector('.help-tip:not([hidden])')
  if(tip){
    tip.hidden=true
    if(event.key==='Escape')event.preventDefault()
  }
}
document.addEventListener('keydown',e=>{if(e.key==='Escape')hideHelp(e)})
document.addEventListener('scroll',hideHelp,true)
window.addEventListener('resize',hideHelp)

function localizedError(error){
  if(locale()==='tr')return String(error)
  const messages={
    'Dosya görev kapsamının dışında.':'The file is outside the task scope.',
    'Bu profil için proje okuma izni kapalı.':'Project read access is off for this profile.',
    'Profil bu dosya işlemine kapalı.':'Profile does not allow this file operation.',
    'Güvenli bir proje kaynak dosyası seçin.':'Choose a safe project source file.',
    'Eski metin dosyada tek bir yerde eşleşmedi. Değişiklik uygulanmadı.':'The original text must match exactly once. Nothing was applied.',
    'Model geçerli bir değişiklik listesi döndürmedi.':'Invalid change list from the model.',
    'Hedef dosya zaten var.':'File already exists.',
    'Görev sırasında izinler değişti. Dosyalara yazılmadı.':'Access changed during the task. No files were written.',
    'Bütçe aşıldı. Dosyalara yazılmadı.':'Budget exceeded. No files were written.',
    'DeepSeek API yanıt vermedi. Anahtarı, bakiyeyi ve bağlantıyı kontrol edin.':'DeepSeek API request failed. Check the key, balance and connection.',
    'DeepSeek API anahtarını bu oturum için bağlayın.':'Connect a DeepSeek API key for this session.',
    'DeepSeek yalnızca doğrudan metin sorularını ve dosya listeli düzenlemeleri destekler.':'DeepSeek supports direct text questions and edits to listed files only.',
    'LM Studio yalnızca doğrudan metin sorularını ve dosya listeli düzenlemeleri destekler.':'LM Studio supports direct text questions and edits to listed files only.',
    'LM Studio yanıt vermedi. Sunucuyu başlatıp modeli yükleyin (127.0.0.1:1234).':'LM Studio did not respond. Start its server and load a model (127.0.0.1:1234).',
    'LM Studio\'da yüklü bir dil modeli yok. Önce modeli yükleyin.':'No language model is loaded in LM Studio. Load one first.',
    'Seçilen model LM Studio\'da yüklü değil.':'The selected model is not loaded in LM Studio.',
    'Model token sınırına düşünürken ulaştı. Daha kısa bir soru deneyin.':'The model reached its token limit while thinking. Try a shorter question.',
    'Her profil için benzersiz bir ad seçin.':'Choose a unique profile name.',
    'Profil adı veya sağlayıcı geçersiz.':'Invalid profile name or provider.',
    'Bu klasör zaten kayıtlı.':'This folder is already registered.',
    'Ayarlar değişti. Yenileyip tekrar deneyin.':'Settings changed. Refresh and try again.',
    'Antigravity için yalnızca bir yerel hesap destekleniyor.':'Antigravity supports one local account.',
    'Var olan bir proje klasörü seçin.':'Choose an existing project folder.',
    'Seçilen profilin kotası dolu. Görev durduruldu.':'Selected profile has reached its quota. Task stopped.',
    'Görev durduruldu.':'Task stopped.',
    'Profil bu projeye kapalı.':'Profile does not have access to this project.',
    'Eş zamanlı ajan sınırına ulaşıldı.':'Concurrent agent limit reached.',
    'Bellek az. Çalışan bir görevin bitmesi gerekiyor.':'Low memory. Wait for a running task to finish.',
    'İlgili kod bulunamadı. Görevi daraltın veya elle kapsam seçin.':'No matching code. Narrow the task or select code manually.',
    'Yönetici kapsam seçmedi. Çalışan çağrılmadı.':'No code selected. The worker was not called.',
    'Geçersiz kod seçimi. Görev durduruldu.':'Invalid code selection. Task stopped.',
    'Yönetici seçim sınırını aştı.':'The manager exceeded the selection limit.'
  }
  const msg=String(error)
  const [reason,usage]=msg.split(' Yönetici: ')
  return (messages[reason]?translate(messages[reason],locale()):reason)+(usage?tr(' Yönetici: ',' Manager: ')+usage:'')
}
function notice(text){
  const target=dialogs.open?$('message'):$('toast')
  target.textContent=localizedError(text)
  target.hidden=false
  if(target.id==='toast'){
    clearTimeout(toastTimer)
    toastTimer=setTimeout(()=>target.hidden=true,5500)
  }
}
function modal(title,body){
  dialogs.innerHTML=`<div class="stack"><div class="spread"><h2 id="modal-title">${esc(title)}</h2><button aria-label="${tr('Kapat','Close')}" class="ghost icon" data-action="close">${icon('close')}</button></div>${body}<p hidden id="message" class="error"></p></div>`
  if(!dialogs.open) dialogs.showModal()
}
async function api(action,data={}){
  if(demo) throw Error(tr('Önizlemede işlem yapılmaz. Gerçek profiller için önizlemeden çıkın.','Exit preview to use your real profiles.'))
  return window.__TAURI__.core.invoke('request',{action,data})
}
function use(snapshot){
  state=snapshot
  cfg=state.config
}
async function save(change){
  const next=structuredClone(cfg)
  change(next)
  use(await api('save',next))
  dialogs.close()
}
const pictures=new Map()
const visibleArt=new IntersectionObserver(entries=>{
  for(const entry of entries)entry.target.classList.toggle('in-view',entry.isIntersecting)
})
function blink(canvas){
  if(document.hidden || cfg.still)return
  const ctx=canvas.getContext('2d'),source=pictures.get(canvas.dataset.brand)
  for(const [x,w] of [[99,21],[159,34]]){
    ctx.fillStyle='#ab7255'
    ctx.fillRect(x,147,w,27)
    ctx.font='bold 10px Consolas,monospace'
    ctx.fillStyle='#291d1d'
    ctx.fillText('\\___/',x,161,w)
    ctx.fillStyle='#e9ad87'
    ctx.fillText('::::::',x,171,w)
  }
  setTimeout(()=>ctx.drawImage(source,94,141,105,38,94,141,105,38),145)
}
document.addEventListener('visibilitychange',()=>document.body.classList.toggle('rest',document.hidden))
function drawArt(){
  visibleArt.disconnect()
  let index=0
  for(const canvas of document.querySelectorAll('canvas[data-brand]')){
    const key=canvas.dataset.brand
    if(!pictures.has(key)){
      const source=document.createElement('canvas')
      source.width=440
      source.height=546
      const ctx=source.getContext('2d')
      const cape=capes[['Codex','Claude','DeepSeek','Gemini'].indexOf(key)] || capes[1]
      const palette={}
      for(const [keys,values] of Object.entries({...shades,'.:+xo%@$':cape.map(c=>'#'+c)})){
        Array.from(keys).forEach((k,j)=>palette[k]=values[j])
      }
      ctx.font='bold 9px Consolas,monospace'
      art.forEach((line,y)=>Array.from(line).forEach((c,x)=>{
        if(palette[c]){ctx.fillStyle=palette[c];ctx.fillText(c,x*5,y*7+7)}
      }))
      pictures.set(key,source)
    }
    canvas.style.animationDelay=-(index++*1.17)+'s'
    canvas.onanimationiteration=()=>blink(canvas)
    visibleArt.observe(canvas)
    canvas.width=440
    canvas.height=546
    canvas.getContext('2d').drawImage(pictures.get(key),0,0)
  }
}
const kitten = name => `<canvas data-brand="${esc(name)}" aria-hidden="true"></canvas>`
function render(){
  document.documentElement.lang=locale()
  document.body.classList.toggle('still',!!cfg.still)
  document.body.classList.toggle('rest',document.hidden)
  $('demo').firstChild.textContent=tr('Örnek veriler · Gerçek hesaplara bağlanılmaz ','Sample data · No real accounts connected ')
  $('demo').querySelector('button').textContent=tr('Önizlemeden çık','Exit preview')
  const navLink=(key,label,img,id=0,count='')=>`<button data-action="${key}" data-id="${id}" class="${page===key && (key!=='project'||id===pid)?'active':''}">${icon(img)}<span class="truncate">${esc(label)}</span>${count}</button>`
  $('nav').innerHTML=navLink('home',tr('Genel Bakış','Overview'),'grid')+navLink('profiles',tr('Profiller','Profiles'),'people',0,`<small>${cfg.profiles.length}</small>`)+
    `<div class="spread"><h3>${tr('Projeler','Projects')}</h3><button class="ghost icon" data-action="folder" title="${tr('Proje ekle','Add project')}" aria-label="${tr('Proje ekle','Add project')}">${icon('plus')}</button></div>`+
    cfg.projects.map(p=>navLink('project',p.name,'folder',p.id)).join('')+
    (cfg.projects.length?'':`<button class="ghost" data-action="folder">${tr('Klasör seç','Choose folder')}</button>`)
  $('settings-link').innerHTML=navLink('benchmark','Benchmark','chart')+navLink('settings',tr('Ayarlar','Settings'),'gear')
  $('demo').hidden=!demo
  if(page==='project' && project()) workspace()
  else if(page==='settings') settings()
  else if(page==='benchmark') benchmark()
  else if(page==='add') profileForm()
  else overview()
  drawArt()
  scheduleQuotaClock()
}
function go(key,id=0,account=0){
  dialogs.close()
  page=key
  pid=id
  if(key==='project'){
    review='auto'
    managerId=0
    roleIndex=account?-1:project().roles.findIndex(r=>['yönetici','manager','gestor','gestionnaire'].includes(r.name.toLowerCase()))
    selected=account || allowed(id).find(p=>p.favorite)?.id || allowed(id)[0]?.id || 0
    tab='chat'
    model=''
  }
  document.querySelector('main').scrollTop=0
  render()
}

const supportsQuota = p => ['Codex','Claude','Gemini'].includes(p.provider)
// A local model stays on this computer, so registered projects may grant it; the paid API stays out.
const grantable = p => supportsQuota(p) || p.provider==='LMStudio'
const apiTool = b => ({DeepSeek:'HTTPS API',LMStudio:tr('Yerel API','Local API')})[b]
const fullTime = seconds => new Date(seconds*1000).toLocaleString(locale())
let quotaBusy=false
function quotaIssue(p){
  if(p.provider==='DeepSeek')return state.deepseek?.[p.id]?tr('DeepSeek · Ücretli API','DeepSeek · Paid API'):availability(p.provider)
  if(p.provider==='LMStudio')return availability(p.provider)
  if(!supportsQuota(p))return tr('Bu sağlayıcının kota sorgusu henüz desteklenmiyor.','This provider does not yet support quota checks.')
  const q=p.quota
  if(q.error)return localizedError(q.error)+(q.observed?tr(' Son başarılı ölçüm ',' Last successful measurement ')+fullTime(q.observed)+'.':'')
  if(!state.tools[p.provider])return availability(p.provider)
  if(!q.observed)return tr('Henüz ölçüm yok. Oturum açtıktan sonra kotayı yenile.','No measurements yet. Refresh quotas after signing in.')
  if(q.observed>unix()+900)return tr('Ölçüm zamanı gelecekte görünüyor. Sistem saatini kontrol edip kotaları yenile.','The timestamp is in the future. Check the system clock and refresh quotas.')
  if(!q.short||!q.weekly)return tr('Sağlayıcı yalnızca bir kota bildirdi. Diğer kota bilinmiyor.','The provider returned only one quota. The other is unknown.')
  if([q.short,q.weekly].some(w=>w.reset && w.reset<=unix()))return tr('Sıfırlanma zamanı geçti. Yeni kotayı öğrenmek için yenile.','The reset time has passed. Refresh to check the current quota.')
  if(unix()-q.observed>900)return tr('Ölçüm 15 dakikadan eski. Otomatik seçim için kotaları yenile.','This measurement is over 15 minutes old. Refresh quotas for automatic selection.')
  return ''
}
function quotaStatus(p,t=unix()){
  const q=p.quota, windows=[q.short,q.weekly].filter(Boolean)
  if(!supportsQuota(p))return 'unknown'
  if(q.error || windows.some(w=>w.used>=100 && w.reset>t))return 'blocked'
  if(!state.tools[p.provider]||!q.observed||windows.length!==2)return 'unknown'
  if(Math.abs(t-q.observed)>900||windows.some(w=>w.reset && w.reset<=t))return 'old'
  return 'current'
}
function quotaLegend(){
  return [['current',tr('Güncel','Current')],['old',tr('Eski','Outdated')],['blocked',tr('Dolu veya hata','Full or failed')],['unknown',tr('Veri yok','Unavailable')]]
    .map(([status,label])=>`<span class="q-${status}">● ${label}</span>`).join('　')
}
function stamp(p){
  const q=p.quota, status=quotaStatus(p), time=q.observed
  const issue=status==='blocked'&&!q.error?tr('Kota dolu.','Quota reached.'):quotaIssue(p)
  const hour=time?new Date(time*1000).toLocaleTimeString(locale(),{hour:'2-digit',minute:'2-digit',hourCycle:'h23'}):'—'
  const label=tr('Son ölçüm','Last measurement')
  const mark={current:'✓',blocked:'!',old:'◷',unknown:'–'}[status]
  const warning=`<span class="q-icon q-${status}" title="${status==='current'?tr('Son 15 dakikada ölçüldü','Measured within 15 minutes'):''}">${mark}</span>`+(issue?`<span class="help-tip" id="issue-${p.id}" role="tooltip" hidden>${esc(issue)}</span>`:'')
  return `<span class="stamp">${warning}<span title="${time?label+' '+fullTime(time):esc(issue)}">${hour}</span></span>`
}
// Only advance the local presentation. Never contact providers on a timer.
let quotaTimer
function scheduleQuotaClock(){
  clearTimeout(quotaTimer)
  if(document.hidden||!$('rows'))return
  const now=unix()
  let delay=Infinity
  for(const {quota:q} of cfg.profiles){
    if(q.observed+901>now)delay=Math.min(delay,q.observed+901-now)
    for(const w of [q.short,q.weekly]){
      if(w?.reset>now)delay=Math.min(delay,w.reset-now,page==='home'||dialogs.open?60:Infinity)
    }
  }
  if(Number.isFinite(delay))quotaTimer=setTimeout(tickQuotas,delay*1000)
}
function tickQuotas(){
  if(!document.hidden && $('rows')){
    const focused=document.activeElement?.closest('#rows button.item')?.dataset.id
    rows()
    if(focused)$('rows').querySelector(`button[data-id="${focused}"]`)?.focus({preventScroll:true})
    const summary=dialogs.open && $('quota-summary')
    if(summary && profile(summary.dataset.id) && supportsQuota(profile(summary.dataset.id)))summary.innerHTML=quotaSummary(profile(summary.dataset.id))
  }
  scheduleQuotaClock()
}
document.addEventListener('visibilitychange',tickQuotas)
function quotaWarnings(){
  for(const tip of $('rows').querySelectorAll('.help-tip')){
    const row=tip.closest('button')
    row.setAttribute('aria-describedby',tip.id)
    const mark=tip.previousElementSibling
    mark.onmouseenter=row.onfocus=()=>showTip(mark,tip)
    mark.onmouseleave=row.onblur=()=>tip.hidden=true
  }
}
function quotaButton(){
  const b=document.querySelector('[data-action=refresh-all]')
  if(!b)return
  const supported=cfg.profiles.some(supportsQuota)
  b.disabled=demo||quotaBusy||!supported
  b.textContent=quotaBusy?tr('Sorgulanıyor…','Checking…'):tr('Kotaları yenile','Refresh quotas')
  const hint=demo?tr('Önizlemede gerçek hesaplara bağlanılmaz.','Preview does not connect to real accounts.'):!supported?tr('Kota sorgusu için Codex, Claude veya Gemini profili ekle.','Add a Codex, Claude or Gemini profile to check quotas.'):
    tr('Codex, Claude ve Gemini kotalarını sırayla sorgular. Modellerden yanıt istenmez.','Checks Codex, Claude and Gemini quotas in sequence without asking models for a response.')
  explain(b,hint,!supported)
}
async function queryQuota(id=0,login=false){
  if(quotaBusy)throw Error(tr('Önce devam eden giriş veya kota sorgusunun bitmesini bekle.','Wait for the current sign-in or quota check to finish.'))
  if(demo)throw Error(tr('Önizlemede gerçek hesaplara bağlanılmaz.','Preview does not connect to real accounts.'))
  const list=id?[profile(id)]:cfg.profiles.filter(supportsQuota)
  const modalButton=dialogs.querySelector('[data-action=refresh]')
  const sameDialog=()=>dialogs.open&&modalButton?.isConnected
  quotaBusy=true
  quotaButton()
  let ok=0
  try{
    for(const [i,p] of list.entries()){
      if(login) notice(tr('Girişi sağlayıcı penceresinde tamamla. Ardından kota sorgulanacak.','Finish signing in with your provider. Accora will then check your quota.'))
      else if(!id) notice(`${i+1}/${list.length} · ${p.name}${tr(' sorgulanıyor…',' checking…')}`)
      try{
        const snapshot=await api(login?'login':'refresh',{id:p.id})
        if(snapshot.config.revision>=cfg.revision)use(snapshot)
        const current=profile(p.id)
        if(current&&!quotaIssue(current))ok++
      }catch(e){
        if(id)throw e
        const current=profile(p.id)
        if(current)current.quota={...current.quota,checked:unix(),error:String(e)}
      }
      if($('rows'))rows()
    }
    if(sameDialog()){
      details(id)
      return
    }
    if(dialogs.open)return
    if(id){
      const p=profile(id)
      if(!p)return
      if(!supportsQuota(p))return notice(tr('Sağlayıcı penceresi açıldı.','Provider window opened.'))
      const issue=quotaIssue(p)
      notice(issue||`${p.name} · ${tr('Kota yenilendi.','Quota refreshed.')}`)
    }else{
      notice(`${ok}/${list.length}${tr(' profilin iki kotası da yenilendi.',' profiles had both quotas refreshed.')}`+(ok<list.length?tr(' Ayrıntı için kırmızı ünlemin üzerine gel.',' Hover over the red exclamation mark for details.'):''))
    }
  }finally{
    quotaBusy=false
    quotaButton()
    scheduleQuotaClock()
  }
}

function meter(limit){
  if(!limit) return `<span class="muted">—</span>`
  if(!limit.reset&&limit.used===0)return `<span class="quota" title="${tr('İlk mesajla başlar','Starts with the first message')}"><span class="track"></span><span class="number">${tr('%0','0%')}</span><span class="tiny">${tr('Başlamadı','Not started')}</span></span>`
  const t=limit.reset-unix()
  if(t<=0)return `<small>${tr('Yenile','Refresh')}</small>`
  const time=t>=86400?`${Math.floor(t/86400)}${tr(' gün ',' d ')}${Math.floor(t%86400/3600)}${tr(' sa',' h')}`:t>=3600?`${Math.floor(t/3600)}${tr(' sa ',' h ')}${Math.floor(t%3600/60)}${tr(' dk',' min')}`:`${Math.ceil(t/60)}${tr(' dk',' min')}`
  const pct=Math.round(limit.used)
  const shown=limit.used>0 && pct===0?'&lt;1':limit.used<100 && pct===100?'&gt;99':pct
  const exact=(limit.used/100).toLocaleString(locale(),{style:'percent',maximumFractionDigits:2})
  const color=pct>=90?'var(--red)':pct>=70?'var(--amber)':'var(--mint)'
  return `<span class="quota" title="${exact} · ${tr('Sıfırlanma ','Resets ')}${new Date(limit.reset*1000).toLocaleString(locale())}"><span class="track"><i style="--meter:${color};width:${limit.used}%"></i></span><span class="number">${locale()==='tr'?'%'+shown:shown+'%'}</span><span class="tiny">${time}</span></span>`
}
function overview(){
  const title=page==='profiles'?tr('Profiller','Profiles'):tr('Genel Bakış','Overview')
  const actions=`<button class="ghost icon" data-action="reload" title="${tr('Yerel verileri yenile','Refresh local data')}" aria-label="${tr('Yerel verileri yenile','Refresh local data')}">${icon('refresh')}</button>${addProfile()}`
  if(!cfg.profiles.length){
    $('page').innerHTML=heading(title,actions)+`<div class="panel blank">${icon('people')}<h2>${tr('İlk profilini ekle','Add your first profile')}</h2><p>${tr('Hesaplarına kısa adlar ver. Projeyi açınca kullanacağın hesabı doğrudan seçebilirsin.','Give each account a short name. You can choose the account when opening a project.')}</p><div class="actions">${addProfile()}${demoButton()}</div></div>`
    return
  }
  $('page').innerHTML=heading(title,actions)+`
    <div class="toolbar">
      <label class="search">${icon('search')}<input type="search" id="query" aria-label="${tr('Profil ara','Search profiles')}" placeholder="${tr('Profil ara…','Search profiles…')}"></label>
      <select id="filter" aria-label="${tr('Sağlayıcı','Provider')}">${options([['',tr('Tüm sağlayıcılar','All providers')],...brands.map(b=>[b,brandName(b)])],'')}</select>
      <button id="favorites" aria-pressed="false">☆ ${tr('Favoriler','Favorites')}</button>
      <span class="grow"></span><small id="total"></small>
      <button data-action="refresh-all">${tr('Kotaları yenile','Refresh quotas')}</button>
    </div><div class="gridlist" id="rows"></div>`
  quotaButton()
  $('query').oninput=rows
  $('filter').onchange=rows
  $('favorites').onclick=e=>{
    const b=e.currentTarget
    b.setAttribute('aria-pressed',b.classList.toggle('active'))
    rows()
  }
  rows()
}
function rows(){
  const q=$('query').value.trim().toLowerCase()
  const found=cfg.profiles.filter(p=>p.name.toLowerCase().includes(q) &&
    (!$('filter').value||$('filter').value===p.provider) && (!$('favorites').classList.contains('active')||p.favorite))
    .sort((a,b)=>Number(b.favorite)-Number(a.favorite))
  $('total').textContent=`${found.length}${tr(' profil',' profiles')}`
  if(page==='profiles'){
    $('rows').innerHTML=`<div class="item labels management"><span>${tr('Profil','Profile')}</span><span>${tr('Sağlayıcı','Provider')}</span><span>${tr('Proje','Project')}</span><span>${tr('Seçim','Selection')}</span><span>${tr('Yerel araç','Local tool')}</span><span class="stamp">${tr('Ölçüm','As of')}</span></div>`+
      found.map(p=>`<button class="item management" data-action="details" data-id="${p.id}">
        <b class="truncate">${p.fast?'⚡ ':''}${p.favorite?'★ ':''}${esc(p.name)}</b>${provider(p.provider)}
        <small>${esc(cfg.projects.find(q=>q.id===p.project)?.name||tr('Tüm projeler','All projects'))}</small>
        <small>${p.automatic?tr('Otomatik','Automatic'):tr('Elle','Manual')}</small><small class="${state.tools[p.provider]?'accent':''}">${apiOnly(p.provider)?apiTool(p.provider):state.tools[p.provider]?tr('Bulundu','Found'):tr('Yok','Missing')}</small>${stamp(p)}
      </button>`).join('')+(found.length?'':`<div class="panel">${tr('Eşleşen profil yok.','No matching profiles.')}</div>`)
    $('rows').insertAdjacentHTML('beforeend',`<div class="legend">${quotaLegend()}</div>`)
    quotaWarnings()
    return
  }
  $('rows').innerHTML=`<div class="item labels"><span>${tr('Profil','Profile')}</span><span>${tr('Sağlayıcı','Provider')}</span><span>${tr('5 saatlik','5 hours')}</span><span>${tr('Haftalık','Weekly')}</span><span class="number">${tr('Giriş','Input')}</span><span class="number">${tr('Çıkış','Output')}</span><span class="stamp">${tr('Ölçüm','As of')}</span></div>`+
    found.map(p=>{
      const n=state.counts[p.id]
      const running=state.runs.some(r=>active(r)&&r.profile===p.id)
      return `<button class="item ${p.favorite?'star':''}" data-action="details" data-id="${p.id}">
        <span class="row">${p.fast?`<span title="${tr('Fast açık · ek tüketim','Fast enabled · extra usage')}">⚡</span>`:''}${p.favorite?`<span class="accent">★</span>`:''}<b class="truncate" title="${esc(p.name)}">${esc(p.name)}</b>${running?`<i class="dot" style="--tone:var(--mint)"></i>`:''}</span>
        ${provider(p.provider)}${meter(p.quota.short)}${meter(p.quota.weekly)}
        <span class="number">${tokens(n?.input)}</span><span class="number">${tokens(n?.output)}</span>${stamp(p)}</button>`
    }).join('')+
    (found.length?'':`<div class="panel">${tr('Eşleşen profil yok.','No matching profiles.')}</div>`)+
    `<div class="legend"><span>${quotaLegend()}</span></div><div class="legend"><span>${tr('Çubuklar kullanılan kotayı, süreler sıfırlanmayı gösterir. &nbsp; — Veri yok','Bars show quota used and time until reset. &nbsp; — No data')}</span><span>${tr('Bugün · Giriş ve çıkış tokenları','Today · Input and output tokens')}</span></div>`
  quotaWarnings()
}

const shades={"~;!|i/az#0N":["#616577","#82869a","#9397a9","#a5aec7","#a6bad5","#bdcdea","#d4def5","#e7ebff","#f6f8ff","#ffffff","#ffffff"],"vwW":["#ff86a8","#ff729c","#ffa3bc"],"s&M":["#d49127","#ffbf2d","#ffde69"],",-=c*uXH8B":["#613a32","#82503d","#945945","#b26b54","#bb7959","#d3916c","#eca47d","#ffbf92","#ffdfbf","#fffff3"],"rVlLY":["#787990","#EF7982","#7788a1","#8a9eb9","#b2c7e2"]}
const capes=[
['156049','1c8557','17a06d','12be89','0ed796','3df9c3','7affdb','c1fff1'],
['73280f','97340d','cc4a07','f36521','ff792b','ff9752','ffbc7a','ffebc2'],
['102c89','1839ac','164de6','1a75ff','179fff','31bfff','78d9ff','d6f6ff'],
['492377','652995','8136d6','994bff','b05cff','ca81ff','e8b9ff','f4e4ff']]

function availability(brand){
  if(brand==='DeepSeek') return tr('Profili kaydet, ardından API anahtarını bağla. Ücretsiz DeepSeek sohbeti bu API’ye dahil değil.','Save the profile, then connect an API key. Free DeepSeek chat does not include this API.')
  if(brand==='LMStudio') return tr('LM Studio’da sunucuyu başlat ve bir model yükle. Accora yalnızca bu bilgisayardaki 127.0.0.1:1234 adresine bağlanır.','Start the LM Studio server and load a model. Accora connects only to 127.0.0.1:1234 on this computer.')
  if(!state.tools[brand]){
    const tool={Codex:'Codex CLI (codex.exe)',Claude:'Claude Code CLI (claude.exe)',Gemini:'Antigravity CLI (agy.exe)'}[brand]
    const note=brand==='Claude'?tr(' Claude Desktop tek başına yeterli değil.',' Claude Desktop alone is insufficient.'):''
    return locale()!=='tr'?`${tool} ${translate('not found.',locale())}${note} ${translate('Save the profile and reopen Accora after installing the tool.',locale())}`:`${tool} bulunamadı.${note} Profili kaydedip aracı kurduktan sonra Accora’yı yeniden açabilirsin.`
  }
  if(brand==='Gemini')return tr('Antigravity CLI tek yerel Google oturumu kullanır. Girişten sonra Gemini grubunun 5 saatlik ve haftalık kotaları sorgulanır.','Antigravity CLI uses a single local Google session. Accora checks the Gemini 5-hour and weekly quotas after sign-in.')
  return tr('Hesabını ve varsa ekibini sağlayıcı penceresinde seç. Giriş tamamlanınca Accora bu profilin kotasını bir kez sorgular.','Select your account and team in the provider window. Once you sign in, Accora checks this profile’s quota once.')
}
const permissions=p=>p?.access||{read:true,edit:false,create:false,terminal:false}
const canWrite=(p,q)=>p && q?.allow_edits && permissions(p).read && (permissions(p).edit||permissions(p).create)
function profileForm(p={}){
  const editing=!!p.id
  let brand=p.provider||'Codex'
  $('page').innerHTML=heading(editing?tr('Profili düzenle','Edit profile'):tr('Profil ekle','Add profile'),`<button data-action="profiles">${tr('Vazgeç','Cancel')}</button>`)+
    `<div class="choices">${brands.map(b=>`<button data-provider="${b}" class="choice" ${disabled(editing&&brand!==b)}>${provider(b)}</button>`).join('')}</div>
    <div class="split">
      <div class="panel stack">
        ${input('name',tr('Profil adı','Profile name'),p.name,tr('Örn. sample-dev','e.g. sample-dev'))}
        ${pick('scope',tr('Proje erişimi','Project access'),[[0,tr('Tüm projeler','All projects')],...cfg.projects.map(q=>[q.id,q.name])],p.project||0)}
        ${toggle('star',tr('Favorilere ekle','Add to favorites'),p.favorite)}
        <div class="field"><label for="auto">${tr('Otomatik hesap seçimine katıl','Include in automatic selection')}</label><input type="checkbox" id="auto" ${checked(p.automatic)}></div>
        <div id="speed">${toggle('fast',tr('Fast · ek tüketim','Fast · extra usage'),p.fast)}<small id="speed-info"></small></div>
        <details id="access-panel" class="permissions">
          <summary>${tr('Profil izinleri','Profile permissions')} · <span id="access-info"></span></summary>
          ${toggle('access-read',tr('Proje dosyalarını oku','Read project files'),permissions(p).read)}
          ${toggle('access-edit',tr('Mevcut dosyaları düzenle','Edit existing files'),permissions(p).edit)}
          ${toggle('access-create',tr('Yeni dosya oluştur','Create files'),permissions(p).create)}
          ${toggle('access-terminal',tr('Ayrı terminal aç','Open separate terminal'),permissions(p).terminal)}
          <small>${tr('Yazmak için proje izni de gerekir. Görevlerde kabuk, kurulum, dosya silme, sunucu ve GitHub komutları kapalıdır.','Writing also needs project permission. Shell, installs, file deletion, server and GitHub commands are disabled for tasks.')}</small>
        </details>
        <div class="actions"><button id="save-profile" data-action="save-profile">${tr('Kaydet','Save')}</button><button class="primary" id="login" data-action="save-login">${tr('Kaydet ve oturum aç','Save and sign in')}</button></div>
      </div>
      <div class="panel preview stack"><div id="portrait"></div><strong id="preview-name"></strong><div id="preview-brand"></div><small id="preview-scope"></small></div>
    </div>`
  const update=()=>{
    $('preview-name').textContent=$('name').value||tr('Profil adı','Profile name')
    $('preview-scope').textContent=$('scope').selectedOptions[0].text
  }
  const rights=['read','edit','create','terminal']
  function syncAccess(){
    const read=$('access-read').checked
    for(const k of rights.slice(1)){
      const field=$('access-'+k)
      field.disabled=!read
      if(!read)field.checked=false
    }
    $('access-info').textContent=!read?tr('Yalnızca metin','Text only'):
      $('access-edit').checked||$('access-create').checked?tr('Yazma açık','Writing enabled'):tr('Salt okunur','Read only')
  }
  for(const k of rights)$('access-'+k).onchange=syncAccess
  function select(value){
    if(value!==brand){
      $('fast').checked=false
      // DeepSeek reads nothing unless the user turns it on: listed files go to a paid API.
      for(const k of rights)$('access-'+k).checked=k==='read'&&value!=='DeepSeek'
    }
    $('access-terminal').closest('.field').hidden=apiOnly(value)
    syncAccess()
    brand=value
    $('speed').hidden=!['Codex','Claude'].includes(brand)
    $('speed-info').textContent=brand==='Claude'?tr('Otomatik görevler dahil, desteklenen modellerde kullanım kredisi harcar. Ekip izni gerekebilir.','Uses credits on supported models, including automatic assignments. Team approval may be required.'):
      tr('Desteklenen modellerde abonelik kotası daha hızlı tükenir. Otomatik atamalara da uygulanır.','Uses subscription quota faster on supported models, including automatic assignments.')
    document.querySelectorAll('.choice').forEach(b=>b.classList.toggle('active',b.dataset.provider===brand))
    $('login').disabled=!state.tools[brand]
    $('login').hidden=apiOnly(brand)
    $('save-profile').textContent=brand==='DeepSeek'?tr('Kaydet ve API’ye bağlan','Save and set up API'):tr('Kaydet','Save')
    explain($('login'),availability(brand),!apiOnly(brand)&&$('login').disabled)
    $('auto').disabled=!supportsQuota({provider:brand})
    explain($('auto'),$('auto').disabled?tr('Bu sağlayıcı için kota sorgusu henüz desteklenmiyor.','Quota checks are unavailable for this provider.'):
      brand==='Gemini'?tr('İki kota da güncelse bu profil otomatik seçimde değerlendirilebilir. Eksik kotada hesap elle seçilebilir.','This profile can be selected automatically when both quotas are current. You can still select it manually.'):'',false)
    $('portrait').innerHTML=kitten(brand)
    $('preview-brand').innerHTML=provider(brand)
    drawArt()
  }
  document.querySelectorAll('.choice').forEach(b=>b.onclick=()=>select(b.dataset.provider))
  $('name').oninput=update
  $('scope').onchange=update
  update()
  select(brand)
  for(const key of ['save-profile','login']){
    $(key).onclick=()=>guard($(key),async()=>{
      const data={...p,name:$('name').value.trim(),provider:brand,project:+$('scope').value,
        access:Object.fromEntries(rights.map(k=>[k,!(apiOnly(brand)&&k==='terminal')&&$('access-'+k).checked])),
        favorite:$('star').checked,automatic:!$('auto').disabled&&$('auto').checked,fast:!$('speed').hidden&&$('fast').checked}
      await save(c=>{
        if(editing) c.profiles[c.profiles.findIndex(a=>a.id===p.id)]=data
        else c.profiles.push(data)
      })
      const id=p.id || cfg.profiles.at(-1).id
      go('profiles')
      if(apiOnly(brand))details(id)
      else if(key==='login') await queryQuota(id,true)
    })
  }
}
function quotaLine(title,w){
  const percent=x=>(x/100).toLocaleString(locale(),{style:'percent',maximumFractionDigits:2})
  const amounts=w&&(!w.reset||w.reset>unix())?`<small>${tr('Kullanılan','Used')} ${percent(w.used)} · ${tr('Kalan','Remaining')} ${percent(100-w.used)}</small>`:''
  return `<div class="spread wrap"><b>${title}</b>${amounts}</div>${meter(w)}`
}
function deepPanel(p){
  const amount=state.deepseek?.[p.id]
  return `<h3>${tr('DeepSeek · Ücretli API','DeepSeek · Paid API')}</h3>`+(amount?
    `<b>${tr('Son bakiye','Last balance')} · ${esc(amount)}</b><div class="actions">
      <button data-action="deep-balance" data-id="${p.id}">${tr('Bakiyeyi yenile','Refresh balance')}</button>
      <button data-action="deep-disconnect" data-id="${p.id}">${tr('Bağlantıyı kes','Disconnect')}</button></div>`:
    `<small>${tr('Anahtar yalnızca bu oturumda tutulur. Bağlarken sadece bakiye sorgulanır.','The key stays in memory for this session. Connecting only checks the balance.')}</small><label class="stack">${tr('API anahtarı','API key')}<input type="password" maxlength="256" autocomplete="off" id="deep-key" spellcheck="false"></label>
      <button data-action="deep-connect" data-id="${p.id}" ${disabled(demo)}>${tr('Bağla ve bakiyeyi kontrol et','Connect and check balance')}</button>`)
}
function quotaSummary(p){
  if(p.provider==='DeepSeek')return deepPanel(p)
  if(p.provider==='LMStudio')return `<h3>${tr('LM Studio · Yerel API','LM Studio · Local API')}</h3><small>${availability(p.provider)}</small>`
  const seen=p.quota.observed, issue=quotaIssue(p)
  const moving=p.provider==='Codex' && p.quota.short?.used===0 && p.quota.short.reset>unix()
  return `<h3>${tr('Kota kullanımı','Quota usage')}</h3>${quotaLine(tr('5 saatlik','5 hours'),p.quota.short)}${quotaLine(tr('Haftalık','Weekly'),p.quota.weekly)}
    <small>${p.quota.checked?tr('Son sorgu ','Last check ')+fullTime(p.quota.checked):tr('Henüz sorgulanmadı','Not checked yet')}${seen&&seen!==p.quota.checked?tr(' · Son ölçüm ',' · Last measurement ')+fullTime(seen):''}</small>
    ${issue?`<div class="row"><span class="q-icon q-${quotaStatus(p)}">${quotaStatus(p)==='blocked'?'!':quotaStatus(p)==='old'?'◷':'–'}</span><small>${esc(issue)}</small></div>`:''}
    ${moving?`<small>${tr('Kullanım %0 iken Codex’in bildirdiği sıfırlanma zamanı yenilemede değişebilir.','At 0% usage, the reset time reported by Codex may change on refresh.')}</small>`:''}`
}
function details(id){
  const p=profile(id), n=state.counts[id]
  const projects=cfg.projects.filter(q=>!p.project||p.project===q.id)
  modal(p.name,`<div class="spread">${provider(p.provider)}<button data-action="edit" data-id="${id}">${tr('Düzenle','Edit')}</button></div>
    <div class="panel stack"><div id="quota-summary" class="stack" data-id="${id}">${quotaSummary(p)}</div>
    ${supportsQuota(p)?`<button data-action="refresh" data-id="${id}" ${disabled(!state.tools[p.provider])}>${esc(p.provider)} ${tr('kotasını yenile','refresh quota')}</button>`:''}</div>
    <div class="stack"><h3>${tr('Bugünkü tokenlar','Today’s tokens')}</h3><div class="spread"><span>${tr('Giriş / Çıkış','Input / Output')}</span><b>${tokens(n?.input)} / ${tokens(n?.output)}</b></div>
    <div class="spread"><span>${tr('Önbellek okuma / yazma','Cache read / write')}</span><b>${tokens(n?.read)} / ${tokens(n?.write)}</b></div></div>
    ${projects.length?pick('target',tr('Bu profille çalış','Use this profile'),projects.map(q=>[q.id,q.name]),projects[0].id):''}
    <div class="actions"><button class="ghost danger" data-action="remove-profile" data-id="${id}">${tr('Kaldır','Remove')}</button>
    <button data-action="login" ${apiOnly(p.provider)?'hidden':''} data-id="${id}" ${disabled(!state.tools[p.provider])}>${tr('Oturum aç','Sign in')}</button>
    ${projects.length?`<button class="primary" data-action="use" data-id="${id}">${tr('Projeyi aç','Open project')}</button>`:`<button class="primary" data-action="folder">${tr('Proje ekle','Add project')}</button>`}</div>`)
  if(!apiOnly(p.provider))explain(dialogs.querySelector('[data-action=login]'),availability(p.provider))
  scheduleQuotaClock()
  const quota=dialogs.querySelector('[data-action=refresh]')
  if(quota?.disabled) explain(quota,availability(p.provider))
}
function folderForm(){
  modal(tr('Proje ekle','Add project'),`${pick('mode',tr('Kaynak','Source'),[['open',tr('Mevcut klasörü aç','Open existing folder')],['new',tr('Boş klasör oluştur','Create empty folder')],['git',tr('Git deposundan al','Clone Git repository')]],'open')}
    <div id="remote" hidden>${input('url',tr('HTTPS depo adresi','HTTPS repository URL'),'','https://…')}</div>
    <label class="stack"><span id="path-label">${tr('Proje klasörü','Project folder')}</span><span class="row"><input class="grow" id="path" placeholder="C:\\Projects\\Sample Lab"><button data-action="browse">${tr('Seç','Choose')}</button></span></label>
    ${input('name',tr('Proje adı','Project name'),'','Sample Lab')}
    <small id="hint"></small><button class="primary" data-action="save-folder" id="create">${tr('Ekle','Add')}</button>`)
  $('mode').onchange=()=>{
    const mode=$('mode').value
    $('remote').hidden=mode!=='git'
    $('path-label').textContent=mode==='open'?tr('Proje klasörü','Project folder'):tr('Üst klasör','Parent folder')
    $('create').textContent={open:tr('Ekle','Add'),new:tr('Klasörü oluştur','Create folder'),git:tr('Depoyu indir ve ekle','Clone and add')}[mode]
    $('hint').textContent=mode==='git'?(state.tools.Git?tr('Yalnızca son sürüm yeni bir klasöre indirilir.','Only the latest revision is downloaded into a new folder.'):tr('Git bulunamadı.','Git not found.')):mode==='new'?tr('Proje adıyla yeni bir alt klasör oluşturulur.','Creates a new subfolder with the project name.'):tr('Dosyalar yerinde kalır. Kopya oluşturulmaz.','Files stay in place. No copy is created.')
    $('create').disabled=mode==='git'&&!state.tools.Git
    explain($('create'),$('create').disabled?tr('Depo indirmek için Git gerekli. Mevcut bir klasörü Git olmadan ekleyebilirsin.','Cloning requires Git. You can add an existing folder without Git.'):'')
  }
  $('mode').onchange()
  $('path').onchange=()=>{
    if($('mode').value==='open'&&!$('name').value) $('name').value=$('path').value.split(/[\\/]/).filter(Boolean).at(-1)||''
  }
}
async function createProject(){
  const mode=$('mode').value, name=$('name').value.trim()
  let path=$('path').value.trim()
  if(!name||!path||cfg.projects.some(q=>q.name.toLowerCase()===name.toLowerCase()))throw Error(tr('Bir klasör ve benzersiz bir proje adı seç.','Select a folder and a unique project name.'))
  if(mode!=='open'){
    path=await api('folder',{path,name,url:mode==='git'?$('url').value.trim():null})
    if($('mode')){
      $('mode').value='open'
      $('mode').onchange()
      $('path').value=path
    }
  }
  await save(c=>c.projects.push({name,path}))
  go('project',cfg.projects.at(-1).id)
  starter()
}
function projectGrants(q){
  const scoped=q.grants!=null
  const key='grants-'+q.id
  const rows=cfg.profiles.filter(p=>grantable(p)&&permissions(p).read&&(!p.project||p.project===q.id)).map(p=>{
    const a=permissions(p), g=scoped?q.grants[p.id]:a
    const modes=[['off',tr('Kapalı','Off')],['read',tr('Salt okunur','Read only')],['create',tr('Yeni dosya oluştur','Create files')]]
    if(a.edit)modes.push(['edit',tr('Mevcut dosyaları düzenle','Edit existing files')],['both',tr('Düzenle ve oluştur','Edit and create')])
    const value=!g?'off':g.create?(g.edit&&a.edit?'both':'create'):g.edit&&a.edit?'edit':'read'
    return `<label class="field"><span>${esc(p.name)}</span><select data-grant="${p.id}">${options(modes,value)}</select></label>`
  }).join('')
  return `<details class="permissions"><summary>${tr('Profil izinleri','Profile permissions')} · ${esc(q.name)}</summary>
    ${scoped?'':toggle(key,tr('Projeye özel izinler','Project-specific permissions'),false)}
    <small>${tr('Yalnız seçili hesaplar. Oluşturma izni bu projeye özeldir. Ayrı terminal kapalıdır.','Only selected accounts. File creation is local to this project. Separate terminals are disabled.')}</small>
    <div id="${key}-list" ${scoped?'':'hidden'}>${rows}</div></details>`
}
function collectGrants(p){
  if(p.grants==null && !$('grants-'+p.id)?.checked)return
  const grants={}
  for(const el of $('grants-'+p.id+'-list').querySelectorAll('[data-grant]')){
    if(el.value!=='off')grants[el.dataset.grant]={edit:['edit','both'].includes(el.value),create:['create','both'].includes(el.value)}
  }
  p.grants=grants
}
// One measured comparison: the same Farm game task run four ways. Lower time and tokens are better.
const benchRuns=[
  ['Codex Desktop · tek hesap','Codex Desktop · single account',351,1047,44],
  ['Codex Desktop + Accora ekibi','Codex Desktop + Accora team',569,2609,44],
  ['Accora · tek Codex','Accora · single Codex',186,422,38],
  ['Accora · otomatik ekip','Accora · automatic team',368,668,43]]
// Two real tasks given through the starter text: where the tokens went (thousands).
const benchTasks=[
  ['Yıldız ve kayıt düzeltmesi','Star and save fix',5,96,[492,237,565]],
  ['Sürüm 3: ses, görsel, 10 bölüm','Version 3: sound, visuals, 10 levels',24,117,[2583,1731,2263]]]
function benchmark(){
  const bars=(rows,max,show)=>rows.map(([name,v])=>`<div class="bench" title="${esc(name)}: ${show(v)}"><span class="truncate">${esc(name)}</span><span class="track"><span style="width:${v/max*100}%"></span></span><b>${show(v)}</b></div>`).join('')
  const chart=(title,i,show)=>`<section class="panel"><h2>${title}</h2>${bars(benchRuns.map(r=>[tr(r[0],r[1]),r[i]]),Math.max(...benchRuns.map(r=>r[i])),show)}</section>`
  const thousands=v=>v.toLocaleString(locale())
  const parts=[tr('Codex Desktop','Codex Desktop'),tr('Güvenlik denetçisi (guardian)','Safety reviewer (guardian)'),tr('Accora hesapları','Accora accounts')]
  const top=Math.max(...benchTasks.flatMap(t=>t[4]))
  const task=t=>{
    const sum=t[4].reduce((a,b)=>a+b,0)
    return `<section class="panel"><h2>${esc(tr(t[0],t[1]))}</h2><small>${tr(`Toplam ${thousands(sum)} bin token · ${t[2]} dk · ${t[3]}/${t[3]} test geçti`,`Total ${thousands(sum)}k tokens · ${t[2]} min · ${t[3]}/${t[3]} tests passed`)}</small>${bars(t[4].map((v,i)=>[parts[i],v]),top,thousands)}</section>`
  }
  $('page').innerHTML=heading('Benchmark')+
    `<h2>${tr('Aynı görev, dört yol','Same task, four ways')}</h2><p><small>${tr('Farm oyunu, sürüm 2 · 20 Aralık 2026 · Gizli testler her koşuda 12/12 geçti.','Farm game, version 2 · 20 Dec 2026 · Hidden tests passed 12/12 in every run.')} ${tr('Token sayıları büyük kısmı ucuz olan önbellek okumasını da içerir. Desktop’ın otomatik güvenlik denetimi (963 ve 773 bin) dahil değildir.','Token counts include cached input, which is most of them. Codex Desktop’s automatic safety review (963k and 773k) is not included.')}</small></p><div class="groups">`+
    chart(tr('Süre · dakika (az olan iyi)','Time · minutes (lower is better)'),2,v=>(v/60).toFixed(1))+
    chart(tr('Token · bin (az olan iyi)','Tokens · thousands (lower is better)'),3,thousands)+
    chart(tr('Kör denetim puanı · 60 üzerinden','Blind review score · out of 60'),4,v=>v+'/60')+`</div>`+
    `<h2>${tr('Codex Desktop + Accora ile gerçek görevler','Real tasks with Codex Desktop + Accora')}</h2><p><small>${tr('Başlangıç metniyle verildi · Token nereye gitti · bin','Given with the starter text · Where the tokens went · thousands')}</small></p><div class="groups">`+
    benchTasks.map(task).join('')+`</div>`
}
function settings(){
  const number=(id,title,value,min,max)=>`<label class="field">${title}<input type="number" id="${id}" value="${value}" min="${min}" max="${max}" required></label>`
  $('page').innerHTML=heading(tr('Ayarlar','Settings'),`<button class="primary" data-action="save-settings">${tr('Kaydet','Save')}</button>`)+`
    <div class="groups">
      <section class="panel"><h2 class="row">${icon('gear')} ${tr('Görünüm','Appearance')}</h2>
        ${pick('language',tr('Dil / Language','Language'),Object.entries(languages),locale())}
        ${toggle('motion',tr('ASCII kedi animasyonu','Animate ASCII kittens'),!cfg.still)}
      </section>
      <section class="panel"><h2 class="row">${icon('people')} ${tr('Hesap seçimi','Account selection')}</h2>
        ${number('parallel',tr('Eş zamanlı görev sınırı','Concurrent task limit'),cfg.parallel,1,8)}
        ${number('reserve',tr('Korunacak kota (%)','Quota reserve (%)'),cfg.reserve,0,80)}
        <p class="setting-note">${tr('Otomatik roller yalnızca son 15 dakikada ölçülmüş iki kotası da uygun hesapları kullanır. Önce 6 saat içinde sıfırlanacak haftalık kotalar değerlendirilir. Sabit hesap değişmez.','Automatic roles require two available quotas checked within 15 minutes. Weekly resets due within 6 hours take priority. Pinned accounts stay fixed.')}</p></section>
      <section class="panel"><h2 class="row">${icon('term')} ${tr('Harici yönetici','External manager')}</h2>
        ${toggle('external',tr('Yerel komutlara izin ver','Allow local commands'),cfg.external)}
        ${toggle('open-new',tr('Yeni projeler ve profiller tam yetkiyle gelsin','New projects and profiles start with full authority'),cfg.open_new)}
        <small>${tr('Açıkken yeni projelerde dosya yazma ve geniş yetki açık gelir, yeni profiller dosya oluşturabilir. Var olan projeler değişmez.','When on, new projects start with writes and wide authority, and new profiles may create files. Existing projects are unchanged.')}</small>
        <small>${tr('Claude Desktop gibi yerel uygulamalar izinli klasörlerden komut çalıştırabilir. İzin aynı Windows kullanıcısının diğer işlemlerini de kapsar.','Local apps such as Claude Desktop can run commands from approved folders. Other processes under the same Windows account also receive access.')}</small>
        ${cfg.projects.map(p=>toggle('allow'+p.id,esc(p.name),p.external)+
          toggle('edit'+p.id,tr('Dosya yazma','Write files')+' · '+esc(p.name),p.allow_edits)+
          `<label class="field">${tr('Test komutu','Test command')} · ${esc(p.name)}<input id="test${p.id}" value="${esc(p.test||'')}" maxlength="160" placeholder="${p.wide?tr('Boş bırak, Accora bulur','Leave empty, Accora finds it'):'node test.cjs'}"></label>`+
          toggle('wide'+p.id,tr('Geniş yetki','Wide authority')+' · '+esc(p.name),p.wide)+projectGrants(p)).join('')||`<small>${tr('Henüz proje yok.','No projects yet.')}</small>`}
        <small>${tr('Dosya yazma yalnızca izinli profiller ve açık düzenleme görevleri için geçerlidir. Yerel komutlar ayrıca etkinleştirilir. Claude çalışanları dosyaları kendi araçlarıyla düzenler ve yalnızca buradaki test komutunu çalıştırabilir.','Writing requires profile permission and an explicit edit task. Local commands are enabled separately. Claude workers edit files with their own tools and may run only the test command set here.')}</small>
        <small>${tr('Geniş yetki açık projede çalışanlar paket kurma dahil komut çalıştırabilir. Silme, commit, push ve yayınlama komutları Claude ve Gemini’de reddedilir. Codex komutları süzülemez; yalnız proje klasörüne yazabilir ve .git salt okunur kalır.','With wide authority, workers may run commands, including package installs. Claude and Gemini still refuse deletion, commit, push and publish commands. Codex commands cannot be filtered; Codex can write only inside the project and .git stays read-only.')}</small>
        <button data-action="guide">${tr('Komut örneği','Command example')}</button></section>
      <section class="panel"><h2 class="row">${icon('folder')} ${tr('Yerel veriler','Local data')}</h2>
        ${number('history',tr('Saklanacak görev durumu','Task records to retain'),cfg.history,0,500)}
        <p class="setting-note">${tr('Accora mesaj metinlerini veritabanına yazmaz. Günlük token sayaçları en fazla 7 günlük dönem için tutulur. Sağlayıcı araçları kendi geçmişlerini ve oturumlarını saklayabilir.','Accora does not store message text in its database. Daily token counts are kept for up to 7 days. Provider tools may retain history and sessions.')}</p>
        ${demo?'':demoButton()}</section>
      <section class="panel"><h2 class="row">${icon('gear')} ${tr('Yerel araçlar','Local tools')}</h2>
        ${[...brands,'Git'].map(b=>`<div class="spread">${b==='Git'?'Git':provider(b)}<small>${state.tools[b]?tr('Bulundu','Found'):apiOnly(b)?apiTool(b):tr('Bulunamadı','Not found')}</small></div>`).join('')}
        <small>${tr('Accora eksik araçları otomatik kurmaz. Araç bulunması, oturumun açık olduğu anlamına gelmez.','Accora never installs missing tools automatically. A detected tool may still require sign-in.')}</small></section>
    </div>`
  for(const p of cfg.projects){
    const key='grants-'+p.id
    if($(key))$(key).onchange=()=>{$(key+'-list').hidden=!$(key).checked}
  }
}
// A starter text for the tool the user will talk to. Accora writes nothing into the project.
const starterTools=['Codex','Claude Desktop','Antigravity','Accora']
function starterText(tool){
  const q=project(), exe=`& '${state.exe.replaceAll("'","''")}'`
  if(tool===3)return tr('Amaç:\nDeğişecek dosyalar:\nBilinmesi gerekenler (arayüzler, kurallar):\nBitti sayılması için:','Goal:\nFiles to change:\nWhat to know (interfaces, rules):\nDone when:')
  const app=starterTools[tool]
  // Every turn of the agent sends its whole chat again, so waiting must cost as few turns as possible.
  const wait=[tr("- Komutu bir kez gönder. Sürerken tek yapacağın, aynı oturumu boş girdiyle ve en uzun süreyle (yield_time_ms: 300000) beklemek. 30–60 saniyelik yoklama yapma.","- Send the command once. While it runs, only wait on the same session with empty input and the longest time (yield_time_ms: 300000). Do not poll every 30–60 seconds."),
    tr("- Komutu bir kez, arka planda (run_in_background) çalıştır ve bitiş bildirimini bekle. Bu arada yoklama yapma.","- Run the command once in the background (run_in_background) and wait for the completion notice. Do not poll meanwhile."),
    tr("- Komutu bir kez gönder ve bitmesini bekle; zaman aşımını 60 dakika yap.","- Send the command once and wait for it; set your timeout to 60 minutes.")][tool]
  // With wide authority Accora finds a missing test command itself; otherwise the agent asks for one first.
  const testRule=q.test||q.wide?tr("- Accora'nın test sonucunu yeterli say; ek doğrulamayı (tarayıcı, simülasyon) yalnız ben istersem yap.","- Treat Accora's test result as enough; do extra checks (browser, simulation) only when I ask.")
    :tr("- Bu projede test komutu yok; Accora işi derleyip sınayamaz. İlk iş bana bir test veya derleme komutu öner (ör. npm test, cargo build), Ayarlar'a ben ekleyeceğim.","- This project has no test command, so Accora cannot build or check the work. First suggest a test or build command (e.g. npm test, cargo build); I will add it in Settings.")
  return tr(`Bu projede seninle (${app}) ve Accora ile çalışacağız. Accora bu bilgisayardaki birden çok yapay zekâ hesabını yönetir: işi böler, her parçaya uygun hesabı ve modeli seçer, büyük işi küçük adımlarla yürütür, her adımdan sonra testi çalıştırır ve takılan adımı durdurur.

Proje klasörü: ${q.path}
Accora komutu: ${exe} (proje klasöründen, PowerShell ile çalıştır)
Test komutu: ${q.test||(q.wide?'Accora kendisi bulur':'tanımlı değil')}

Senin işin:
- Benimle konuş, ne yapılacağını netleştir, kararları birlikte verelim.
- Küçük işleri (birkaç satır, tek dosya) kendin yap.
- Büyük işleri Accora'ya ver. Hedefi, verdiğimiz kararları ve bitti sayılma ölçütünü yaz. Profil, model, bölme veya adım seçme; bunları Accora yapar.

Komut:
@'
<hedef>
'@ | ${exe} do - | Out-String

Kurallar:
${wait}
- İş sürerken status, report, usage veya help çalıştırma ve proje dosyalarını okuma; her ek adım bu sohbetin tamamını yeniden harcar.
- Çıkan sonuç kısa ve yeterlidir. Her çalışanın task, plan_steps, changed, model_used, new_tokens ve tests alanlarını bana göster; ayrıca rapor sorgulama.
${testRule}
- Accora'ya verdiğin işi kendin tekrar yapma, dosyaları baştan okuma; değişiklikleri benimle incele.
- Bir iş bitip yeni ve ayrı bir iş başlayınca bana yeni sohbet açmamı hatırlat; uzayan sohbet her adımda daha pahalıya gelir.

Şimdi bir şey çalıştırma; önce ne yapmak istediğimi sor.`,`In this project we will work with you (${app}) and Accora. Accora manages several AI accounts on this computer: it splits the work, picks the right account and model for each part, runs large work in small steps, runs the test after each step and stops a step that is stuck.

Project folder: ${q.path}
Accora command: ${exe} (run from the project folder in PowerShell)
Test command: ${q.test||(q.wide?'Accora finds it':'not set')}

Your job:
- Talk with me, make the work clear and decide together.
- Do small changes (a few lines, one file) yourself.
- Give large work to Accora. Write the goal, our decisions and when it counts as done. Do not choose profiles, models, splits or steps; Accora does that.

Command:
@'
<goal>
'@ | ${exe} do - | Out-String

Rules:
${wait}
- While it runs, do not run status, report, usage or help, and do not read project files; every extra step spends this whole chat again.
- The result is short and complete. Show me task, plan_steps, changed, model_used, new_tokens and tests for each worker; do not query reports as well.
${testRule}
- Do not redo or reread work you gave to Accora; review the changes with me.
- When one job is done and a separate one starts, remind me to open a new chat; a long chat costs more on every step.

Do not run anything yet; first ask me what I want to do.`)
}
function starter(){
  const q=project()
  modal(tr('Nereden çalışacaksın?','Where will you work?'),`<p>${tr('Seçtiğin araç için başlangıç metni kopyalanır. Yeni sohbetin başına yapıştır. Accora seçilirse görev şablonu kopyalanır.','The starter text for your tool is copied. Paste it at the start of a new chat. Accora copies a task template.')}</p>
    <div class="actions">${starterTools.map((n,i)=>`<button data-action="starter" data-id="${i}">${esc(n)}</button>`).join('')}</div>
    ${cfg.external&&q.external?'':`<small>${tr('Ajanın Accora komutlarını çalıştırabilmesi için Ayarlar → Harici yönetici bölümünde yerel komutları ve bu projeyi aç.','To let the agent run Accora commands, allow local commands and this project in Settings → External manager.')}</small>`}
    <small id="starter-note"></small><pre class="example" id="starter-text" hidden></pre>`)
}
async function copyStarter(tool){
  const text=starterText(tool)
  $('starter-text').textContent=text
  $('starter-text').hidden=false
  try{await navigator.clipboard.writeText(text);$('starter-note').textContent=tr('Kopyalandı.','Copied.')}
  catch{$('starter-note').textContent=tr('Kopyalanamadı; metni aşağıdan seçip kopyala.','Could not copy; select the text below.')}
}
function guide(){
  const exe=state.exe.replaceAll("'","''")
  const brief=cfg.profiles.find(p=>['Claude','Gemini'].includes(p.provider)&&p.id===selected)||
    cfg.profiles.find(p=>['Claude','Gemini'].includes(p.provider))
  const name=(brief?.name||profile(selected)?.name||'sample-dev').replaceAll("'","''")
  modal(tr('Yerel yöneticiyle kullanım','Using a local manager'),`<p>${tr('Ayarlar’da yerel komutları ve ilgili projeyi etkinleştirip kaydet. Claude Desktop’ta aynı klasörü aç. Ardından PowerShell üzerinden bu komutları kullanabilirsin.','Enable local commands and the relevant project in Settings and save. Open the same folder in Claude Desktop and use the following PowerShell commands.')}</p>
    <pre class="example">${esc(`& '${exe}' profiles\n& '${exe}' usage\n& '${exe}' --text ${brief?'ask':'run'} '${name}' '17 × 23' | Out-String`)}</pre>
    <small>${tr('Basit işleri doğrudan çöz. Gerekirse yalnızca soruyu ilet, yanıtı tekrar doğrulatma. Claude ve Gemini için ask basit hesapları yerelde çözer, quick her zaman modele sorar. Dosya incelemek için run kullan. --text yalnızca yanıtı döndürür.','Handle simple tasks directly. Delegate only the question when needed. For Claude and Gemini, ask solves basic arithmetic locally and quick always calls the model. Use run for file review and --text for the reply alone.')}</small>`)
}

function roleForm(i){
  const q=project()
  const role=q.roles[i]||{name:'',profile:0,provider:'Codex'}
  modal(i<0?tr('Rol ekle','Add role'):tr('Rolü düzenle','Edit role'),`${input('name',tr('Rol adı','Role name'),role.name,tr('Yönetici, Geliştirici, Tasarımcı…','Manager, Developer, Designer…'))}
    ${pick('brand',tr('Sağlayıcı','Provider'),[...brands.filter(b=>b!=='LMStudio').map(b=>[b,b]),['Desktop',tr('Claude Desktop · Harici yönetici','Claude Desktop · External manager')]],role.provider)}
    <div class="stack" id="assignment">
      ${pick('account',tr('Hesap','Account'),[],0)}
      ${input('model',tr('Model kimliği (isteğe bağlı)','Model ID (optional)'),role.model,tr('Sağlayıcı varsayılanı','Provider default'))}
    </div><small id="hint"></small>
    <div class="actions">${i>=0?`<button data-action="remove-role" class="danger" data-id="${i}">${tr('Rolü kaldır','Remove role')}</button>`:''}<button class="primary" data-action="save-role" data-id="${i}">${tr('Kaydet','Save')}</button></div>`)
  $('brand').onchange=()=>{
    const brand=$('brand').value
    $('assignment').hidden=brand==='Desktop'
    const automatic=supportsQuota({provider:brand})
    const list=choices(allowed(pid).filter(p=>p.provider===brand))
    if(automatic)list.unshift([0,tr('Otomatik · güncel kotalar','Automatic · Current quotas')])
    $('account').innerHTML=options(list,role.profile)
    $('model').value=role.provider===brand?role.model||'':''
    $('hint').textContent=brand==='Desktop'?tr('Yönetim Claude Desktop’ta kalır. Erişimi Ayarlar’dan ayrıca etkinleştir.','Claude Desktop manages the task. Enable access separately in Settings.'):
      list.length?tr('Bir hesap seçersen bu rol her zaman onu kullanır. Kota dolduğunda işlem durur.','A selected account stays assigned to this role. Work stops if its quota runs out.'):tr('Önce bu sağlayıcı için bir profil ekle.','Add a profile for this provider first.')
  }
  $('brand').onchange()
}
function context(){
  const q=project(), role=q.roles[roleIndex]
  const id=role?role.profile||state.suggestions[`${q.id}:${role.provider}`]||0:selected
  const p=allowed(pid).find(p=>p.id===id)
  const chosen=role?role.model:model
  const manager=!role && p && supportsQuota(p) && managerId ? allowed(pid).find(a=>a.id===managerId && a.id!==id && a.provider==='Claude') : null
  const scope=manager && p.provider!=='Codex' && review!=='text'?review:''
  const quick=apiOnly(p?.provider)||(!permissions(p).read||(manager?review==='text':quickMode)) && ['Claude','Gemini'].includes(p?.provider)
  const focus=!quick && (!manager||scope==='manual') && ['Claude','Gemini'].includes(p?.provider) ? ($('code-focus')?.value||'').split(/\r?\n/).map(s=>s.trim()).filter(Boolean) : []
  const key=JSON.stringify([pid,role?.name,p?.id,chosen,quick,manager?.id,scope,focus])
  return {q,role,p,key,chosen,quick,manager,focus,scope}
}
const teamResults=new Map(), pendingTeams=new Set()
const teamState=s=>({
  unused:tr('Seçilmedi','Not selected'),
  running:tr('Çalışıyor…','Running…'),stopping:tr('Durduruluyor','Stopping'),stopped:tr('Durduruldu','Stopped'),
  queued:tr('Sırada','Queued'),finished:tr('Tamamlandı','Finished'),blocked:tr('Atlandı','Skipped'),
  failed:tr('Başarısız','Failed'),interrupted:tr('Kesildi','Interrupted')
})[s]||'—'
// Tasks are created and run by the manager through the CLI. The window shows them and edits the memory.
async function tasksView(q){
  const data=demo?{active:[],done:[],note:''}:await api('tasks',{id:q.id})
  if(tab!=='tasks'||pid!==q.id)return
  const owner=id=>id?esc(profile(id)?.name||'#'+id):'—'
  const item=t=>`<details class="permissions"><summary><strong>#${t.id}</strong> ${esc(t.title)} · <small>${esc(t.state)} · ${owner(t.owner)}</small></summary>
    <small>${t.files.map(esc).join(' · ')}</small>
    <ul>${t.criteria.map(c=>`<li>${c.done?'✓':'○'} ${esc(c.text)}${c.evidence?` <small>— ${esc(c.evidence)}</small>`:''}</li>`).join('')}</ul>
    ${t.progress?`<pre class="example">${esc(t.progress)}</pre>`:''}</details>`
  $('page').insertAdjacentHTML('beforeend',`<section class="panel stack">
    <h2>${tr('Proje hafızası','Project memory')}</h2>
    <textarea id="task-note" rows="5" maxlength="8000" placeholder="${tr('Hedef, kararlar, sıradaki adım…','Goal, decisions, next step…')}">${esc(data.note)}</textarea>
    <div class="actions"><button data-action="save-note">${tr('Kaydet','Save')}</button></div>
    <small>${tr('Görevler ve hafıza Accora veritabanında tutulur, projeye dosya yazılmaz. Görevleri yönetici accora task komutlarıyla açar ve yürütür.','Tasks and memory are kept in Accora’s database, never as files in the project. The manager creates and runs tasks with accora task commands.')}</small>
  </section><section class="panel stack"><h2>${tr('Açık görevler','Open tasks')} · ${data.active.length}</h2>
    ${data.active.map(item).join('')||`<small>${tr('Açık görev yok.','No open tasks.')}</small>`}
  </section><section class="panel stack"><h2>${tr('Son kapananlar','Recently closed')}</h2>
    ${data.done.map(t=>`<small>#${t.id} ${esc(t.title)}</small>`).join('')||`<small>—</small>`}</section>`)
}
function teamView(q){
  const profiles=allowed(q.id).filter(p=>supportsQuota(p)&&permissions(p).read&&state.tools[p.provider])
  // A local model may work on its own files but cannot plan, so it is never a manager.
  const helpers=allowed(q.id).filter(p=>p.provider==='LMStudio'&&permissions(p).read)
  const lead=profiles.find(p=>p.id===managerId)||profiles.find(p=>p.provider==='Claude')||profiles[0]
  const locked=pendingTeams.has(q.id)
  $('page').insertAdjacentHTML('beforeend',`<section class="panel stack" id="batch-input">
    ${!profiles.length||profiles.length+helpers.length<2?tr('En az iki uygun profil gerekli.','At least two eligible profiles are required.'):`
    <div class="spread wrap">${pick('batch-lead',tr('Yönetici','Manager'),choices(profiles),lead.id)}
    <label class="stack">${tr('Token bütçesi','Token budget')}<input id="batch-budget" type="number" min="1" max="9007199254740991" step="1" placeholder="${tr('Sınırsız','Unlimited')}"></label></div>
    <details class="permissions"><summary>${tr('Çalışanlar','Workers')} · <span id="batch-count"></span></summary>
      <div class="actions"><button id="batch-all" class="compact">${tr('Tümünü seç','Select all')}</button><button id="batch-none" class="compact">${tr('Seçimi temizle','Clear selection')}</button></div>
      <div id="batch-members"></div></details>
    <textarea id="batch-text" rows="3" placeholder="${tr('Hedefi ve kabul koşullarını yaz…','Describe the goal and acceptance criteria…')}"></textarea>
    ${toggle('batch-auto',tr('Çalışanları yönetici seçsin','Let the manager choose workers'),true)}
    <small>${tr('Otomatik seçim kota yedeğini korur. Kapalıyken her seçili profil bir görev alır.','Auto selection respects quota reserves. Turn it off to use every checked worker.')} · ${tr('Eş zamanlı','Parallel')} ${cfg.parallel}</small>
    ${q.allow_edits?toggle('batch-retry',tr('Uygulanamayan düzenlemeyi bir kez tekrarla','Retry a rejected patch once'),false):''}
    <div class="spread wrap">${q.allow_edits?toggle('batch-edit',tr('Dosyalara uygula','Apply to files'),false):`<small>${tr('Salt okunur','Read only')}</small>`}
    <button id="batch-start" class="primary">${tr('Ekibe dağıt','Dispatch tasks')}</button></div>`}
  </section><section class="panel stack" id="batch-report" hidden></section>`)
  const last=!demo&&teamResults.get(q.id)
  if(last)paintTeam(last)
  if(!demo)watchTeam(q.id,$('batch-report'))
  if(!$('batch-lead'))return
  const selectedWorkers=()=>[...document.querySelectorAll('#batch-members input:checked')].map(el=>+el.value)
  const count=()=>{$('batch-count').textContent=selectedWorkers().length+' / '+(profiles.length-1+helpers.length)}
  function members(){
    $('batch-members').innerHTML=[...profiles.filter(p=>p.id!==+$('batch-lead').value),...helpers].map(p=>{
      const a=permissions(p), grants=canWrite(p,q)?[a.edit&&tr('Mevcut dosyaları düzenle','Edit existing files'),a.create&&tr('Yeni dosya oluştur','Create files')].filter(Boolean).join(' · '):tr('Salt okunur','Read only')
      return `<label class="field"><span>${esc(p.name)} · ${provider(p.provider)}<br><small>${grants}${p.fast?' · Fast':''}</small></span><input type="checkbox" value="${p.id}" ${checked(p.automatic)}></label>`
    }).join('')
    count()
  }
  $('batch-lead').onchange=members
  members()
  $('batch-members').onchange=count
  for(const k of ['all','none'])$('batch-'+k).onclick=()=>{for(const el of $('batch-members').querySelectorAll('input'))el.checked=k==='all';count()}
  $('batch-start').disabled=locked
  $('batch-start').onclick=()=>{
    const prompt=$('batch-text').value.trim(),workers=selectedWorkers()
    if(!prompt||!workers.length||!$('batch-budget').reportValidity())return notice(tr('Görev ve çalışan seçin.','Choose workers and enter a task.'))
    const payload={project:q.id,manager:+$('batch-lead').value,workers,prompt,budget:Number($('batch-budget').value),edit:!!$('batch-edit')?.checked,
      auto:$('batch-auto').checked,retry_failed:!!$('batch-retry')?.checked}
    modal(tr('Ekip görevi','Team task'),`<strong>${esc(q.name)} · ${esc(profile(payload.manager).name)}</strong>
      <p>${workers.map(i=>esc(profile(i).name)+(profile(i).fast?' · Fast':'')).join(', ')}</p>
      <p class="accent">${payload.edit?tr('Yönetici dosyaları seçer. Profil ve proje izinleri geçerlidir.','The manager selects write targets. Project and profile permissions apply.'):tr('Salt okunur','Read only')}</p>
      <small>${payload.auto?tr('Yönetici, otomatik seçime açık adaylardan seçim yapar. Bir adım bütçeyi aşabilir.','The manager chooses from auto-enabled candidates. A step may exceed the budget.'):tr('İstek tüm seçili profillere gider. Bir adım bütçeyi aşabilir.','All selected profiles receive the request. One step can exceed the budget.')}</small>
      <button class="primary" id="batch-go">${tr('Ekibe dağıt','Dispatch tasks')}</button>`)
    $('batch-go').onclick=()=>{dialogs.close();sendTeam(payload).catch(notice)}
  }
}
async function sendTeam(payload){
  const id=payload.project
  if(pendingTeams.has(id)||demo)return
  pendingTeams.add(id)
  teamResults.delete(id)
  if($('batch-start'))$('batch-start').disabled=true
  try{
    const work=api('team',payload)
    watchTeam(id,$('batch-report'))
    poll()
    const result=await work
    teamResults.set(id,result)
    if(!demo&&pid===id)paintTeam(result)
  }finally{
    pendingTeams.delete(id)
    if(!demo){
      const snapshot=await api('load')
      if(snapshot.config.revision>=cfg.revision)use(snapshot)
      if(pid===id&&$('batch-start'))$('batch-start').disabled=false
      paintRuns()
    }
  }
}
async function watchTeam(id,target){
  try{
    while(!demo&&target&&target===$('batch-report')&&pid===id){
      const report=await api('report',{id})
      if(demo||target!==$('batch-report')||pid!==id)return
      const local=teamResults.get(id)
      if(report&&(!local||report.id>local.id))paintTeam(report)
      if(!pendingTeams.has(id)&&!active(report||{}))return
      await new Promise(resolve=>setTimeout(resolve,1400))
    }
  }catch(e){notice(e)}
}
function paintTeam(r){
  const box=$('batch-report')
  if(!box||!r?.rows)return
  const fmt=v=>v==null?'—':v.toLocaleString(locale())
  const metrics=x=>[x.tokens,x.input,x.output,x.cache_read,x.cache_write,x.thinking,x.tool_calls,x.read_result_bytes,x.written_bytes].map(v=>`<td>${fmt(v)}</td>`).join('')
  const fields=[tr('Profil','Profile'),tr('Durum','Status'),'Token',tr('Giriş','Input'),tr('Çıkış','Output'),'Cache ↓','Cache ↑',tr('Düşünme','Reasoning'),tr('Araç','Tools'),tr('Okunan B','Read B'),tr('Yazılan B','Written B')]
  box.hidden=false
  if($('batch-start'))$('batch-start').disabled=active(r)||pendingTeams.has(pid)
  box.innerHTML=`<div class="spread wrap"><h2>${tr('Tüketim raporu','Usage report')} #${r.id}</h2>
    ${active(r)?`<button class="danger compact" data-action="stop-team" data-id="${r.id}" ${disabled(r.state==='stopping')}>${tr('Ekibi durdur','Stop team')}</button>`:`<small>${fullTime(r.started)}</small>`}</div>
    <div class="spread wrap"><span>${teamState(r.state)} · ${r.finished}/${r.workers} · ${tr('Tekrar','Retries')} ${r.retries}</span>
      <strong class="accent">${fmt(r.total.tokens)}${r.budget?' / '+fmt(r.budget):''} token</strong></div>
    ${r.error?`<p class="error">${esc(r.error)}</p>`:''}
    ${r.unknown?`<small class="q-old">${tr('Tüketimi bilinmeyen çağrılar','Calls with unknown usage')} · ${r.unknown}</small>`:''}
    <div class="batch-scroll"><table><thead><tr>${fields.map(x=>'<th>'+x+'</th>').join('')}</tr></thead><tbody>
    ${r.rows.map((a,i)=>`<tr><td>${i?i+' · ':''}${esc(profile(a.profile)?.name||'#'+a.profile)}${i?'':' · '+tr('Yönetici','Manager')}</td><td>${teamState(a.state)}</td>${metrics(a)}</tr>`).join('')}
    </tbody><tfoot><tr><td colspan="2">${tr('Toplam','Total')}</td>${metrics(r.total)}</tr></tfoot></table></div>
    <small>${tr('— bilinmiyor. Cache ve düşünme toplamla örtüşebilir. I/O tüm işlem trafiğidir.','— means unknown. Cache and reasoning can overlap totals. I/O includes all process transfers.')} ${tr('Okunan B, dosya aracından dönen metindir. Yazılan B, uygulanan dosyaların tam boyutudur.','Read B counts returned file text. Written B counts whole files saved.')}</small>
    ${r.rows.map((a,i)=>{
      const w=a.resources
      const text=[a.reason,a.task,a.error,a.answer].filter(Boolean).join('\n')
      const quota=k=>{
        const pct=n=>n==null?'—':fmt(Math.round(n*100)/100)+'%'
        return pct(a.before?.[k]?.used)+' → '+pct(a.after_quota?.[k]?.used)+(a.delta?.[k]!=null?' (+'+fmt(a.delta[k])+')':'')
      }
      return `<details class="permissions"><summary>${esc(profile(a.profile)?.name||'#'+a.profile)}${a.model_used?' · '+esc(a.model_used):''} · ${fmt(a.elapsed_ms)} ms${a.after?.length?' · ← '+a.after.join(', '):''}</summary>
      <small>${w?`CPU ${fmt(w.cpu_ms)} ms · Peak commit ${fmt(w.peak_commit)} B · I/O ↓${fmt(w.io_read)} ↑${fmt(w.io_write)} B · `:''}${tr('Okuma','Reads')} ${fmt(a.read_calls)} · ${tr('Yazılan dosyalar','Files written')} ${fmt(a.written_files)}</small>
      ${a.run?`<p class="setting-note">${tr('Model','Model')} · ${esc(a.model||tr('varsayılan','default'))} · ${tr('Düşünme','Reasoning')} · ${esc(a.effort||'—')} ·${tr('5 saat','5 hours')} ${quota('short')} · ${tr('Haftalık','Weekly')} ${quota('weekly')}${a.retry_of?' · '+tr('Tekrar','Retries')+' #'+a.retry_of:''}</p>`:''}
      ${text?`<pre class="example">${esc(text)}</pre>`:''}</details>`
    }).join('')}`
}
function workspace(){
  const {q,role,p,chosen}=context()
  const tools=`<button data-action="folder-info">${icon('folder')} ${tr('Proje','Project')}</button><button data-action="role-form" data-id="-1">${icon('plus')} ${tr('Rol ekle','Add role')}</button>`
  $('page').innerHTML=heading(q.name,tools)+`
    <div class="tabs">
      <button data-action="chat" class="${tab==='chat'?'active':''}">Terminal</button>
      <button data-action="batch" class="${tab==='batch'?'active':''}">${tr('Ekip görevi','Team task')}</button>
      <button data-action="team" class="${tab==='team'?'active':''}">${tr('Ekibim','My team')} · ${q.roles.length}</button>
      <button data-action="tasks" class="${tab==='tasks'?'active':''}">${tr('Görevler','Tasks')}</button>
      <span class="grow"></span><button data-action="reload">${icon('refresh')} ${tr('Yenile','Refresh')}</button>
    </div>`+(tab!=='batch'&&q.roles.length?`<div class="team">${q.roles.map((r,i)=>{
      const a=profile(r.profile||state.suggestions[`${pid}:${r.provider}`])
      return `<button class="role ${i===roleIndex?'active':''}" data-action="${tab==='team'?'role-form':'select-role'}" data-id="${i}" style="--tone:${colors[r.provider]}" title="${esc([r.name,r.model,a?.name].filter(Boolean).join(' · '))}">
        ${kitten(r.provider)}<span class="grow"><strong>${esc(r.name)}</strong><b>${r.provider==='Desktop'?'Claude Desktop':esc(r.provider)}</b>
        <small>${r.provider==='Desktop'?tr('Harici','External'):esc(a?.name||tr('Otomatik','Automatic'))}</small></span><i class="dot"></i></button>`
    }).join('')}</div>`:'')+`<div id="runs"></div>`
  if(tab==='batch'){teamView(q);paintRuns();return}
  if(tab==='tasks'){tasksView(q).catch(notice);return}
  if(tab==='team'){
    $('page').insertAdjacentHTML('beforeend',`<div class="panel stack"><h2>${q.roles.length?tr('Düzenlemek için bir rol seç','Select a role to edit'):tr('Bu projede henüz rol yok','No roles in this project yet')}</h2>
      <p class="muted">${tr('Doğrudan bir hesapla çalışabilir veya istediğin rolleri ekleyebilirsin. Yönetici isteğe bağlıdır.','Use an account directly or add roles. A manager is optional.')}</p><div class="actions"><button data-action="role-form" data-id="-1">${tr('Rol ekle','Add role')}</button><button data-action="chat">${tr('Terminale dön','Back to terminal')}</button></div></div>`)
  }else{
    const managers=!role && p && state.tools.Claude ? allowed(pid).filter(a=>a.provider==='Claude' && a.id!==p.id && permissions(a).read && permissions(p).read) : []
    const header=`<div class="termbar"><div class="row wrap"><span class="accent">${icon('term')}</span>
      ${role?`<strong>${esc(role.name)}</strong><small>${esc(p?.name||role.provider)}${chosen?' · '+esc(chosen):''}</small><button class="compact" data-action="direct">${tr('Hesap seç','Select account')}</button>`:
        `<select aria-label="${tr('Profil','Profile')}" id="direct">${options([[0,tr('Hesap seç','Select account')],...choices(allowed(pid))],selected)}</select>
        <input aria-label="Model" id="direct-model" value="${esc(model)}" placeholder="${p?.provider==='DeepSeek'?'deepseek-flash':p?.provider==='LMStudio'?tr('Yüklü model','Loaded model'):tr('Varsayılan model','Default model')}" maxlength="60">`}
      ${managers.length && supportsQuota(p)?`<select id="manager" aria-label="${tr('Hafif yönetici','Lightweight manager')}" title="${tr('Claude görevi bir kez yönlendirir. İki profil de token kullanır.','Claude routes the task once. Both profiles use tokens.')}">
        <option value="0">${tr('Yönetici yok','No manager')}</option><optgroup label="${tr('Hafif yönetici','Lightweight manager')}">${options(managers.map(a=>[a.id,tr('Yönetici · ','Manager · ')+a.name]),managerId)}</optgroup></select>`:''}
      </div><div class="actions">${role?`<button class="compact" data-action="role-form" data-id="${roleIndex}">${tr('Rolü düzenle','Edit role')}</button>`:''}
      ${p&&permissions(p).terminal&&state.tools[p.provider]?`<button class="compact" data-action="terminal">${tr('Ayrı terminal','Separate terminal')}</button>`:''}</div></div>`
    const deep=p?.provider==='DeepSeek', local=p?.provider==='LMStudio'
    const ready=deep?!role&&!!state.deepseek?.[p.id]:local?!role:p&&(permissions(p).read||p.provider!=='Codex')&&state.tools[p.provider]&&supportsQuota(p)
    let content
    if(ready){
      content=`<div class="log" id="log" role="log"></div>
        <div class="stack entry"><div class="compose"><span class="accent">${icon('term')}</span>
          <textarea rows="1" id="prompt" aria-label="${tr('Mesaj','Message')}" placeholder="${esc(p.name)}${tr(' profiline yaz…',' · Write a message…')}"></textarea>
          <button class="icon primary" aria-label="${tr('Gönder','Send')}" data-action="send">${icon('send')}</button></div>
          ${deep?`<small class="q-old">${tr('DeepSeek · Ücretli API','DeepSeek · Paid API')} · ${tr('Yalnızca bu mesaj gönderilir. Dosya ve geçmiş eklenmez. Yanıt en fazla 1.024 token. API kullanımı ücretlidir.','Only this message is sent. No files or history. Replies are capped at 1,024 tokens. API charges apply.')}</small>`:''}
          ${local?`<small class="q-old">${tr('LM Studio · Yerel API','LM Studio · Local API')} · ${tr('Yalnızca bu mesaj gönderilir. Dosya ve geçmiş eklenmez. Yanıt bu bilgisayarda üretilir.','Only this message is sent. No files or history. The reply is generated on this computer.')}</small>`:''}
          <div class="spread wrap"><small id="stats"></small><div class="actions">
            ${!role && canWrite(p,q)?`<button class="compact" data-action="write-task">${tr('Dosyalara uygula','Apply to files')}</button>`:''}
            ${['Claude','Gemini'].includes(p.provider)?`<button class="compact" data-action="quick">${tr('Hızlı soru','Quick question')}</button>`:''}
            <select id="task-scope" class="compact" aria-label="${tr('Görev kapsamı','Task scope')}" hidden><option value="auto">${tr('Otomatik','Automatic')}</option><option value="economy">${tr('Ekonomik','Economy')}</option><option value="deep">${tr('Derin inceleme','Deep review')}</option><option value="manual">${tr('Manuel','Manual')}</option><option value="text">${tr('Yalnızca metin','Text only')}</option></select>
            <button class="ghost compact" data-action="clear">${tr('Yeni sohbet','New chat')}</button></div></div>
          <details class="task-options"><summary>${tr('Görev ayarları','Task settings')}</summary>
            <div class="row wrap">
              ${p.provider==='Gemini'?`<label>${tr('Düşünme','Reasoning')} <select id="effort" class="compact">${options([['',tr('Varsayılan','Default')],['low',tr('Düşük','Low')],['medium',tr('Orta','Medium')],['high',tr('Yüksek','High')],['none',tr('Kapalı','Off')],['xhigh',tr('Çok yüksek','Very high')],['max',tr('Maksimum','Maximum')]],'')}</select></label>`:''}
              <label>${tr('Token bütçesi','Token budget')} <input class="compact" type="number" id="budget" min="1" step="1" placeholder="${tr('Sınırsız','Unlimited')}"></label>
            </div>
            <small>${tr('Bütçe her görevde yeniden başlar. Metin boyutu ve yönetici tüketimi kontrol edilir. Gemini adım sonunda durabilir. Tek adım bütçeyi aşabilir.','The budget resets for each task. Accora checks text size and manager usage. Gemini can stop after a step. A single step may exceed the budget.')}</small>
            <label id="focus-label" hidden>${tr('Yalnızca seçili kod · her satıra bir dosya','Selected code only · one file per line')}
              <textarea id="code-focus" rows="2" spellcheck="false" placeholder="src/main.py:run,10-25&#10;src/lib.rs:40-78"></textarea>
              <small>${tr('Python için üst düzey işlev adı, diğer diller için satır aralığı. Seçim yapıldığında dosya araçları ve geçmiş kapanır.','Enter a top-level Python function name or a line range. Selecting code disables file tools and chat history.')}</small>
            </label>
          </details>
        </div>`
    }else{
      const desktop=role?.provider==='Desktop'
      const hint=desktop?`${tr('Claude Desktop’ta bu klasörü aç. Yerel erişim ','Open this folder in Claude Desktop. Local access is ')}${cfg.external&&q.external?tr('açık','on'):tr('kapalı','off')}.`:
        deep&&role?tr('DeepSeek yalnızca doğrudan metin sorularını destekler.','Select DeepSeek directly for text-only questions.'):p&&!permissions(p).read?tr('Bu profil için proje okuma izni kapalı.','Project read access is off for this profile.'):p?availability(p.provider):role?tr('Uygun profil bulunamadı. Kotayı yenile veya rolü bir hesaba sabitle.','No profile available. Refresh quotas or assign an account to the role.'):tr('Bu proje için bir profil seç veya ekle.','Select or add a profile for this project.')
      content=`<div class="blank">${icon('term')}<p>${esc(hint)}</p>${desktop?`<button data-action="guide">${tr('Komutları göster','Show commands')}</button>`:p?`<button data-action="details" data-id="${p.id}">${tr('Profili aç','Open profile')}</button>`:role&&supportsQuota(role)?`<button data-action="check-role">${tr('Uygun hesapları kontrol et','Check eligible accounts')}</button>`:addProfile()}</div>`
    }
    $('page').insertAdjacentHTML('beforeend',`<section class="term panel">${header}${content}</section>`)
    if($('direct'))$('direct').onchange=()=>{selected=+$('direct').value;model='';managerId=0;render()}
    if($('direct-model'))$('direct-model').onchange=()=>{model=$('direct-model').value.trim();paintChat()}
    if(ready){
      if($('manager'))$('manager').onchange=()=>{managerId=+$('manager').value;review='auto';paintChat()}
      $('task-scope').onchange=()=>{review=$('task-scope').value
        if(review==='manual')document.querySelector('.task-options').open=true
        paintChat()}
      $('code-focus').oninput=paintChat
      $('prompt').onkeydown=e=>{
        if(e.key==='Enter'&&!e.shiftKey&&!e.isComposing){e.preventDefault();document.querySelector('[data-action=send]').click()}
      }
      paintChat()
    }
  }
  paintRuns()
}
function paintRuns(){
  if(!$('runs')) return
  const running=state.runs.filter(r=>r.project===pid&&active(r))
  $('runs').hidden=!running.length
  $('runs').innerHTML=running.map(r=>`<div class="run spread">#${r.id} · ${esc(profile(r.profile)?.name)}${tr(' çalışıyor ',' running ')}<button class="compact danger" data-action="stop" data-id="${r.id}" ${disabled(r.state==='stopping')}>${tr('Durdur','Stop')}</button></div>`).join('')
}
function paintChat(){
  if(!$('log'))return
  const {p,key,quick,manager,focus,scope}=context(), chat=chats.get(key)
  if(!p)return
  if($('manager'))$('manager').disabled=!!chat?.busy
  $('task-scope').hidden=!manager || p.provider==='Codex'
  $('task-scope').disabled=!!chat?.busy || p.provider==='Codex'
  $('task-scope').value=review
  $('focus-label').hidden=quick || p.provider==='Codex' || !!manager && scope!=='manual'
  for(const id of ['effort','budget','code-focus'])if($(id))$(id).disabled=!!chat?.busy
  const write=document.querySelector('[data-action=write-task]')
  if(write){
    write.hidden=quick||!!focus.length||!!manager&&!!scope&&scope!=='auto'
    write.disabled=!!chat?.busy||!canWrite(p,project())
  }
  const mode=document.querySelector('[data-action=quick]')
  if(mode){
    mode.hidden=!!manager||!permissions(p).read
    mode.title=tr('Dosyasız tek soru. Basit tamsayı işlemleri yerelde çözülür.','One question without files. Simple integer arithmetic runs locally.')
    mode.setAttribute('aria-pressed',String(quick))
    mode.classList.toggle('primary',quick)
    mode.disabled=!!chat?.busy
    $('prompt').placeholder=quick?tr('Tek soru yaz… Dosyalar ve önceki mesajlar kullanılmaz.','Ask a question… No files or prior messages will be included.'):p.name+tr(' profiline yaz…',' · Write a message…')
  }
  const route=manager?`<span class="accent">${esc(manager.name)} → ${esc(p.name)}</span> · ${quick?tr('Yalnızca metin','Text only'):tr('Salt okunur proje incelemesi','Read-only project review')}\n${scope && scope!=='manual'?tr('Yönetici dosya ve simge adlarından seçim yapar. Çalışan yalnızca seçilen kodu görür.','The manager picks from file and symbol names. The worker receives only the selected code.'):tr('Her mesaj bağımsızdır. İki profil de token kullanır.','Each message is independent. Both profiles use tokens.')}`:''
  $('log').innerHTML=chat?.lines.map(([question,answer])=>`<p class="question">› ${esc(question)}</p><p>${esc(answer)}</p>`).join('')||route||
    `<span class="accent">${esc(p.name)} · ${p.provider}</span>\n${quick?tr('Hızlı soru açık. Yalnızca yazdığın metin işlenir. Her soru bağımsızdır.','Quick question is on. Only the current message is sent. Each question is independent.'):tr('Gönder salt okunur çalışır. Yazma için proje ve profil izinlerini açıp Dosyalara uygula seç.','Send is read-only. Enable writing for both project and profile, then select Apply to files.')}`
  $('log').scrollTop=$('log').scrollHeight
  const n=state.counts[p.id]
  $('stats').textContent=`${chat?.busy?tr('Çalışıyor…','Running…'):focus.length?tr('Yalnızca seçili kod','Selected code only'):tr('Salt okunur','Read only')}  ·${tr('  Bugün  ','  Today  ')}↓ ${tokens(n?.input)}${tr(' giriş   ',' input   ')}↑ ${tokens(n?.output)}${tr(' çıkış   ',' output   ')}·  ${tokens(n?.read)}${tr(' önbellek okuma',' cache read')}`
  document.querySelector('[data-action=send]').disabled=!!chat?.busy
  document.querySelector('[data-action=clear]').disabled=!!chat?.busy
}
let polling=false
async function poll(){
  if(polling||demo)return
  polling=true
  try{
    while(!demo&&(pendingTeams.size||state.runs.some(active)||[...chats.values()].some(c=>c.busy))){
      await new Promise(resolve=>setTimeout(resolve,1200))
      if(demo)break
      const runs=await api('status')
      if(demo)break
      state.runs=runs
      paintRuns()
    }
  }catch(e){notice(e)}finally{polling=false}
}
async function send(confirmed=false,edit=false,files=[]){
  const {p,key,role,chosen,manager,focus,scope}=context(), prompt=$('prompt').value.trim()
  const deep=p?.provider==='DeepSeek', listed=apiOnly(p?.provider)
  // API questions are always isolated; their file edits are not.
  const quick=context().quick&&!(listed&&edit)
  if(!p||!prompt||chats.get(key)?.busy)return
  if(scope==='manual' && !focus.length)throw Error(tr('Manuel inceleme için kod seçin.','Select code for a manual review.'))
  if(!$('budget').reportValidity())return
  const budget=Number($('budget').value),effort=$('effort')?.value||''
  if(demo)throw Error(tr('Örnek hesaplara mesaj gönderilmez.','Cannot send messages to demo accounts.'))
  if(edit){
    if(role||quick||focus.length||!canWrite(p,project())||manager&&scope&&scope!=='auto')return
    if(!confirmed){
      const a=permissions(p)
      const ops=[a.edit&&tr('Mevcut dosyaları düzenle','Edit existing files'),a.create&&tr('Yeni dosya oluştur','Create files')].filter(Boolean)
      modal(tr('Dosyalara uygula','Apply to files'),`<p>${esc(project().name)} · ${esc(p.name)}</p><p>${ops.join(' · ')}</p>
        <small>${tr('Tek görev. Sohbet geçmişi gönderilmez.','One task. Chat history is excluded.')}</small>
        ${deep?`<small>${tr('DeepSeek · Ücretli API','DeepSeek · Paid API')} · ${tr('Listelenen dosyaların tam metni API’ye gönderilir. API kullanımı ücretlidir.','The full text of the listed files is sent to the API. API charges apply.')}</small>`:''}
        ${listed&&!deep?`<small>${tr('LM Studio · Yerel API','LM Studio · Local API')} · ${tr('Listelenen dosyaların tam metni yalnızca bu bilgisayardaki LM Studio’ya gönderilir.','The full text of the listed files goes only to LM Studio on this computer.')}</small>`:''}
        <label class="stack">${listed?tr('Gönderilecek ve yazılabilecek dosyalar · satır başına bir yol','Files to send and write · one path per line'):tr('Yazılabilecek dosyalar · satır başına bir yol. Boşsa proje kapsamı geçerli.','Writable files · one path per line. Leave empty for project scope.')}
          <textarea id="write-files" rows="2" spellcheck="false" placeholder="src/main.ts" ${listed?'required':''}></textarea></label>
        <button class="primary" id="approve-write">${deep?tr('Ücretli isteği gönder','Send paid request'):tr('Dosyalara uygula','Apply to files')}</button>`)
      $('approve-write').onclick=()=>{
        if(!$('write-files').reportValidity())return
        const paths=$('write-files').value.split(/\r?\n/).map(v=>v.trim().replaceAll('\\','/')).filter(Boolean)
        dialogs.close()
        if(context().key===key&&$('prompt').value.trim()===prompt)send(true,true,paths).catch(notice)
      }
      return
    }
  }
  if(p.provider==='DeepSeek'&&!confirmed){
    modal(tr('DeepSeek · Ücretli API','DeepSeek · Paid API'),`<p>${esc(p.name)} · ${esc(chosen||'deepseek-flash')}</p><p>${tr('Yalnızca bu mesaj gönderilir. Dosya ve geçmiş eklenmez. Yanıt en fazla 1.024 token. API kullanımı ücretlidir.','Only this message is sent. No files or history. Replies are capped at 1,024 tokens. API charges apply.')}</p><button id="deep-send" class="primary">${tr('Ücretli isteği gönder','Send paid request')}</button>`)
    $('deep-send').onclick=()=>{
      dialogs.close()
      if(context().key===key&&$('prompt').value.trim()===prompt)send(true).catch(notice)
    }
    return
  }
  const chat=chats.get(key)||{lines:[],session:''}
  const line=[prompt,tr('Yanıt bekleniyor…','Waiting for a reply…')]
  chat.lines.push(line)
  if(chat.lines.length>40)chat.lines.shift()
  chat.busy=true
  chats.set(key,chat)
  $('prompt').value=''
  paintChat()
  poll()
  try{
    const response=await api('run',{project:pid,profile:p.id,model:chosen,role:role?.name||'',prompt,edit,files,session:edit?'':chat.session,quick,manager:manager?.id||0,effort,budget,focus,scope:edit?'':scope})
    line[1]=(response.local?tr('Yerel · 0 token · ','Local · 0 tokens · '):'')+response.reply.text
    if(response.changed)line[1]=tr('Yazılan dosyalar','Files written')+'\n'+response.changed.join('\n')
    if(response.manager)line[1]+=`\n\n${response.manager.name} · ${response.manager.tokens}  →  ${response.name} · ${response.tokens}  |${tr('  Toplam ','  Total ')}${response.total_tokens} token`
    else if(!response.local)line[1]+=`\n\n${response.tokens} token`
    if(response.reply.thinking)line[1]+=`${tr(' · Düşünme ',' · Reasoning ')}${response.reply.thinking}`
    if(response.budget)line[1]+=`${tr(' · Bütçe ',' · Budget ')}${response.budget}${response.over_budget?tr(' aşıldı',' exceeded'):''}`
    if(response.focus)line[1]+='\n'+response.focus.join('\n')
    chat.session=response.reply.session
  }catch(e){line[1]=localizedError(e)}
  finally{
    chat.busy=false
    if(!demo){
      const snapshot=await api('load')
      if(snapshot.config.revision>=cfg.revision)use(snapshot)
      paintChat()
      paintRuns()
      if($('rows'))rows()
    }
  }
}

function preview(){
  if(quotaBusy)throw Error(tr('Önce kota sorgusunun bitmesini bekle.','Wait for the quota check to finish.'))
  if([...chats.values()].some(c=>c.busy))throw Error(tr('Önizleme için çalışan sohbeti bekle.','Wait for the active chat to finish before opening preview.'))
  const names=['sample-dev','Demo 02','Demo 03','Demo 04','Demo 05',tr('Kişisel','Personal'),'Sample lead','Sample API','Sample Web','Sample UX','Sample review','DeepSeek']
  const profiles=names.map((name,i)=>({
    id:i+1,name,provider:i<6?'Codex':i<10?'Claude':brands[i-8],project:0,favorite:i===0,automatic:i<5,
    quota:i>=10?{}:{short:{used:[32,18,45,63,82,9,27,13,24,76][i],reset:unix()+4800+900*i},
      weekly:{used:[50,65,45,72,91,28,36,82,64,53][i],reset:unix()+(i?48+i:3)*3600},observed:unix()}
  }))
  const roles=[tr('Yönetici','Manager'),tr('Geliştirici','Developer'),tr('Tasarımcı','Designer'),tr('Güvenlik','Security')].map((name,i)=>({
    name,provider:['Desktop','Codex','Gemini','DeepSeek'][i],profile:[0,1,11,12][i],model:''
  }))
  const projects=['Sample Lab','Demo Web','Demo API'].map((name,i)=>({id:21+i,name,path:tr('Örnek klasör','Sample folder'),roles,external:false}))
  demo=true
  use({config:{profiles,projects,language:cfg.language,still:cfg.still,reserve:10,parallel:2,history:50,external:false},
    tools:{Codex:true,Claude:true,Gemini:true,Git:true},exe:'accora.exe',runs:[],suggestions:{},
    counts:Object.fromEntries(profiles.slice(0,10).map(({id})=>[id,{input:12400*id,output:2130*id,read:25000*id,write:0}]))})
  go('home')
}
async function guard(button,fn){
  if(button.disabled)return
  button.disabled=true
  try{await fn()}catch(e){notice(e)}finally{button.disabled=false}
}
async function act(action,id){
  switch(action){
    case 'close':return dialogs.close()
    case 'demo':return preview()
    case 'leave':use(await window.__TAURI__.core.invoke('request',{action:'load',data:{}}));demo=false;return go('home')
    case 'reload':use(await api('load'));render();return poll()
    case 'project':case 'home':case 'profiles':case 'settings':case 'benchmark':case 'add':return go(action,id)
    case 'folder':return folderForm()
    case 'browse':{
      const path=await api('pick')
      if(path&&$('path')){$('path').value=path;$('path').onchange()}
      return
    }
    case 'save-folder':return createProject()
    case 'deep-connect':case 'deep-balance':case 'deep-disconnect':{
      const entry=$('deep-key'), key=entry?.value
      if(entry)entry.value=''
      const snap=await api(action,{id,key})
      if(!demo&&snap.config.revision>=cfg.revision)use(snap)
      if(dialogs.open&&dialogs.querySelector('[data-id="'+id+'"]'))details(id)
      if(page==='project'&&context().p?.id===id)render()
      else if($('rows'))rows()
      return
    }
    case 'details':return details(id)
    case 'login':return queryQuota(id,true)
    case 'edit':dialogs.close();page='add';return profileForm(profile(id))
    case 'use':return go('project',+$('target').value,id)
    case 'remove-profile':
      return modal(tr('Profili kaldır','Remove profile'),`<p>${esc(profile(id).name)} ${tr('listeden kaldırılır. Sayaçları ve görev durumları silinir. Sağlayıcının oturum dosyaları diskte kalır.','will be removed with its counters and task records. Provider sessions remain on disk.')}</p><button class="danger" data-action="confirm-remove" data-id="${id}">${tr('Listeden kaldır','Remove from list')}</button>`)
    case 'confirm-remove':
      if(cfg.projects.some(q=>q.roles.some(r=>r.profile===id)))throw Error(tr('Önce bu profile sabitlenmiş rolleri değiştir.','Reassign the roles pinned to this profile first.'))
      await save(c=>c.profiles=c.profiles.filter(p=>p.id!==id))
      return go('profiles')
    case 'refresh':return queryQuota(id)
    case 'refresh-all':return queryQuota()
    case 'check-role':{
      if(quotaBusy)return
      const target=pid, role=context().role,button=document.querySelector('[data-action=check-role]')
      quotaBusy=true
      button.textContent=tr('Sorgulanıyor…','Checking…')
      try{
        const snap=await api('role-quotas',{id:target,role:role.name})
        if(!demo&&snap.config.revision>=cfg.revision)use(snap)
      }finally{
        quotaBusy=false
        if(button.isConnected)render()
        else quotaButton()
      }
      return
    }
    case 'save-settings':
      for(const el of document.querySelectorAll('input[type=number]'))if(!el.reportValidity())return
      await save(c=>{
        for(const field of ['parallel','history','reserve']) c[field]=+$(field).value
        c.language=$('language').value
        c.still=!$('motion').checked
        c.external=$('external').checked
        c.open_new=$('open-new').checked
        c.projects.forEach(p=>{
          p.external=$('allow'+p.id).checked
          p.allow_edits=$('edit'+p.id).checked
          p.test=$('test'+p.id).value.trim()
          p.wide=$('wide'+p.id).checked
          collectGrants(p)
        })
      })
      render()
      return notice(tr('Ayarlar kaydedildi.','Settings saved.'))
    case 'guide':return guide()
    case 'start-text':return starter()
    case 'starter':return copyStarter(id)
    case 'folder-info':{
      const p=project(), repos=demo?[]:await api('repositories',{id:p.id})
      const selectors=repos.length?`<h3>${tr('Otomatik kapsamdaki alt depolar','Nested repositories in automatic scope')}</h3>
        ${repos.map((name,i)=>toggle('repo-'+i,esc(name),p.repositories?.includes(name))).join('')}
        <button id="save-repos">${tr('Kapsamı kaydet','Save scope')}</button>`:''
      modal(p.name,`<p>${esc(p.path)}</p>${selectors}<small>${tr('Klasör ve dosyaları korunur. Listeden kaldırırsan projeye ait roller de kaldırılır.','Files and folders are kept. Removing this project also removes its roles.')}</small><div class="actions"><button class="danger" data-action="remove-project">${tr('Listeden kaldır','Remove from list')}</button><button data-action="start-text">${tr('Başlangıç metni','Starter text')}</button><button data-action="settings">${tr('Erişim ayarları','Access settings')}</button></div>`)
      if(repos.length)$('save-repos').onclick=()=>guard($('save-repos'),async()=>{
        const selected=repos.filter((_,i)=>$('repo-'+i).checked)
        await save(c=>c.projects.find(q=>q.id===p.id).repositories=selected)
        notice(tr('Kapsam kaydedildi.','Scope saved.'))
      })
      return
    }
    case 'remove-project':
      if(cfg.profiles.some(p=>p.project===pid))throw Error(tr('Önce bu projeye özel profillerin proje erişimini değiştir.','Change access for profiles restricted to this project first.'))
      await save(c=>c.projects=c.projects.filter(q=>q.id!==pid))
      return go('home')
    case 'chat':case 'team':case 'batch':case 'tasks':tab=action;return render()
    case 'save-note':{
      const text=$('task-note').value
      await api('note',{id:pid,text})
      render()
      return notice(tr('Proje hafızası kaydedildi.','Project memory saved.'))
    }
    case 'stop-team':return api('stop-team',{project:pid,id})
    case 'role-form':return roleForm(id)
    case 'save-role':{
      const provider=$('brand').value, desktop=provider==='Desktop'
      if(!desktop&&!$('account').value)throw Error(tr('Profil seç.','Select a profile.'))
      const role={provider,name:$('name').value.trim(),profile:desktop?0:+$('account').value,model:desktop?'':$('model').value.trim()}
      await save(c=>{
        const roles=c.projects.find(q=>q.id===pid).roles
        if(id<0)roles.push(role)
        else roles[id]=role
      })
      roleIndex=id<0?project().roles.length-1:id
      tab='chat'
      return render()
    }
    case 'remove-role':
      await save(c=>c.projects.find(q=>q.id===pid).roles.splice(id,1))
      roleIndex=-1
      return render()
    case 'select-role':managerId=0;roleIndex=id;return render()
    case 'direct':selected=context().p?.id||selected;roleIndex=-1;model='';render();return $('direct').focus()
    case 'quick':quickMode=!quickMode;return paintChat()
    case 'terminal':return modal(tr('Ayrı terminal','Separate terminal'),`<p>${esc(context().p.name)}${tr(' profiliyle ',' · ')}${esc(project().name)} ${tr('klasöründe sağlayıcının terminali açılır. Dosyalar değişebilir. Kabuk araçları kapalı başlar.','opens in the provider terminal. Files may change. Shell tools start disabled.')}</p><small>${tr('Bu pencere bağımsızdır. Görev sınırı ve sayaçlar burada uygulanmaz.','This window runs independently. Task limits and counters do not apply.')}</small><button class="primary" data-action="launch">${tr('Terminali aç','Open terminal')}</button>`)
    case 'launch':await api('terminal',{id:context().p.id,project:pid,model:context().chosen});return dialogs.close()
    case 'write-task':return send(false,true)
    case 'send':return send()
    case 'clear':chats.delete(context().key);return paintChat()
    case 'stop':await api('stop',{id});state.runs=await api('status');return paintRuns()
  }
}
document.addEventListener('click',event=>{
  const b=event.target.closest('button[data-action]')
  if(b&&!['save-profile','save-login'].includes(b.dataset.action))guard(b,()=>act(b.dataset.action,Number(b.dataset.id||0)))
})
dialogs.addEventListener('close',()=>{if($('deep-key'))$('deep-key').value=''})
async function init(){
  art=(await api('art')).split(/\r?\n/)
  use(await api('load'))
  render()
  poll()
}
init().catch(e=>{$('page').textContent=`${tr('Accora başlatılamadı.','Could not start Accora.')} ${e}`})
