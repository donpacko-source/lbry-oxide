/* ---- PC: Filter (Betriebssystem, Art, KI-Gruppen), Größe, KI-Info ---- */
function pcDev(){const u=navigator.userAgent||'';if(/Android/i.test(u))return['android','Android'];if(/Windows/i.test(u))return['windows','Windows'];if(/iPhone|iPad|iPod/i.test(u))return null;if(/Mac OS X|Macintosh/i.test(u))return['macos','macOS'];if(/Linux|X11/i.test(u))return['linux','Linux'];return null}
const PC_FLT={
 software:[['windows','Windows',['windows','exe','msi','win64','win']],['linux','Linux',['linux','appimage','deb','rpm','flatpak']],['android','Android',['android','apk']],['macos','macOS',['macos','mac','dmg','osx']],['games','Spiele',['game','games','spiel','gaming']],['tools','Werkzeuge',['tool','tools','utility','utilities']],['foss','Open Source',['foss','opensource','open-source','gpl']]],
 ai:[['llm','Sprachmodelle',['llm','gguf','llama','mistral','ollama']],['img','Bild',['stable-diffusion','sdxl','flux','lora','comfyui']],['aud','Sprache & Audio',['whisper','tts','rvc','voice','speech']],['emb','Embeddings',['embedding','embeddings','tokenizer','bert']],['ds','Datensätze',['dataset','datasets','parquet','jsonl']],['tool','Werkzeuge',['onnx','tflite','notebook','jupyter','webui']]],
 other:[['doc','Dokumente',['pdf','docs','documentation','dokument']],['arc','Archive',['archive','zip','backup']],['data','Daten',['data','csv','database','datenbank']],['font','Schriften',['font','fonts','schrift','typeface']],['tpl','Vorlagen',['template','templates','vorlage']],['script','Skripte & Configs',['script','scripts','config','dotfiles','bash']],['mod','Mods',['mod','mods','modding','minecraft','skyrim']]]};
function pcFltList(){const l=(PC_FLT[pcs.kind]||[]).slice();if(pcs.kind==='software'){const d=pcDev();if(d){const f=PC_FLT.software.find(z=>z[0]===d[0]);if(f)l.unshift(['dev',T0('Für mein Gerät')+' ('+d[1]+')',f[2]])}}return l}
function pcEffTags(){if(pcs.tags)return pcs.tags;const f=pcFltList().find(z=>z[0]===pcs.flt);return f?f[2].join(', '):''}
function pcFltPaint(){const b=$('pcflt');b.textContent='';const l=pcFltList();if(!l.length)return;
 const mk=(id,label)=>{const x=el('button','fc'+((pcs.flt===id&&!pcs.tags)?' on':''),T0(label));x.type='button';x.onclick=()=>{pcs.flt=id;pcs.tags='';$('pctags').value='';pcPaint();pcLoad(false)};b.appendChild(x)};
 mk('','Alle');l.forEach(z=>mk(z[0],z[1]))}
function pcSizeOk(x){const z=pcs.size;if(!z)return true;const n=+x.size||0;if(!n)return false;return z==='s'?n<=100*1048576:z==='m'?n>100*1048576&&n<=2048*1048576:n>2048*1048576}
const PC_AIX=/\.(gguf|ggml|ggla|safetensors|ckpt|pt|pth|onnx|tflite|mlmodel|pkl|pickle|joblib|h5|hdf5|keras|npz|npy|llamafile|engine|nemo|pb|parquet|arrow|jsonl|ipynb)$/i;
function pcIsAi(x){const n=x.file_name||x.name||'';return PC_AIX.test(n)||/(^|[\\/])(pytorch_model[^\\/]*\.bin|tokenizer\.(json|model))$/i.test(n)}
const PC_PICKLE=new Set(['ckpt','pt','pth','pkl','pickle','joblib','bin','h5','hdf5','keras']);
function pcAiPickle(x){const e=pcExt(x),n=x.file_name||x.name||'';return PC_PICKLE.has(e)&&(e!=='bin'||/pytorch_model|adapter_model|model/i.test(n))&&pcIsAi({file_name:n})||(e==='bin'&&/pytorch_model/i.test(n))}
const PC_AIF={gguf:['GGUF','läuft mit llama.cpp, Ollama, LM Studio, KoboldCpp'],ggml:['GGML (alt)','altes Format, neuere Programme erwarten GGUF'],ggla:['GGLA (LoRA für llama.cpp)',''],safetensors:['Safetensors','für Transformers, ComfyUI, Automatic1111, Kohya'],onnx:['ONNX','läuft mit ONNX Runtime auf vielen Geräten'],tflite:['TensorFlow Lite','für Handy und kleine Geräte'],ckpt:['Checkpoint (Pickle)',''],pt:['PyTorch (Pickle)',''],pth:['PyTorch (Pickle)',''],bin:['PyTorch-Gewichte (Pickle)',''],pkl:['Python-Pickle',''],pickle:['Python-Pickle',''],joblib:['Joblib (Pickle)',''],h5:['Keras/HDF5',''],hdf5:['Keras/HDF5',''],keras:['Keras',''],llamafile:['Llamafile (ausführbar)','enthält ein Programm: nur starten, wenn du dem Kanal vertraust'],mlmodel:['Core ML','für Apple-Geräte'],engine:['TensorRT-Engine','läuft nur auf der GPU, für die sie gebaut wurde'],nemo:['NVIDIA NeMo',''],pb:['TensorFlow',''],parquet:['Datensatz (Parquet)','lesbar mit pandas, DuckDB, Hugging Face datasets'],arrow:['Datensatz (Arrow)',''],jsonl:['Datensatz (JSON Lines)','eine Zeile pro Beispiel'],ipynb:['Jupyter-Notebook','enthält Code, der erst läuft, wenn du ihn selbst startest'],npz:['NumPy-Archiv',''],npy:['NumPy-Array','']};
function pcAiInfo(x){const n=x.file_name||x.name||'',e=pcExt(x),o={};
 const f=PC_AIF[e]||(/tokenizer/i.test(n)?['Tokenizer','gehört zu einem Modell']:null);if(f){o.fmt=f[0];o.use=f[1]}
 const pm=/(?:^|[^a-z0-9])(\d+x)?(\d+(?:[.,]\d+)?)\s?([bm])(?![a-z0-9])/i.exec(n);if(pm)o.params=(pm[1]||'')+pm[2]+pm[3].toUpperCase();
 const qm=/(?:^|[^a-z0-9])((?:IQ|Q)\d(?:_[A-Z0-9]+){0,2}|F16|F32|BF16|FP16|FP8|INT8|INT4|AWQ|GPTQ)(?![a-z0-9])/i.exec(n);if(qm)o.quant=qm[1].toUpperCase();
 if(x.size&&/^(gguf|ggml|safetensors|onnx|pt|pth|ckpt|bin)$/.test(e))o.mem=fmt(Math.round(x.size*1.15));
 o.pickle=pcAiPickle(x);o.safe=e==='safetensors'||e==='gguf';return o}
function pcAiBox(x){const i=pcAiInfo(x),box=el('div','pcai');box.appendChild(el('div','sm',T0('KI-Datei')));
 if(i.fmt)box.appendChild(pcKV(T0('Format'),i.fmt));if(i.use)box.appendChild(pcKV(T0('Läuft mit'),T0(i.use)));if(i.params)box.appendChild(pcKV(T0('Parameter (laut Name)'),i.params));if(i.quant)box.appendChild(pcKV(T0('Quantisierung'),i.quant));
 if(i.mem)box.appendChild(pcKV(T0('Speicherbedarf (grob)'),'≈ '+i.mem+' RAM/VRAM'));
 if(i.safe)box.appendChild(el('div','okn',T0('Dieses Format enthält nur Zahlen (Gewichte) und führt keinen Code aus.')));
 return box}
