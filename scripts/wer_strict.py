import json,unicodedata,glob,os,sys
os.chdir(os.environ.get('FLEURS_DIR','data/fleurs_eval'))
def norm(s):
    s=unicodedata.normalize('NFC',s).lower()
    s=''.join(' ' if unicodedata.category(c).startswith('P') else c for c in s)
    return s.split()
def ed(a,b):
    d=list(range(len(b)+1))
    for i,x in enumerate(a,1):
        p,d[0]=d[0],i
        for j,y in enumerate(b,1):
            p,d[j]=d[j],min(d[j]+1,d[j-1]+1,p+(x!=y))
    return d[len(b)]
items=json.load(open(os.environ.get('VAAKYA_ROOT','.')+'/reports/data/asr_indic_indic-ctc.json'))['fleurs']['items']
ic={i['file']:i['hyp'] for i in items}
rows=[];T=[0,0,0,0,0]
for lang in ['hi','mr','ur','te','ta','kn','ml','bn','gu','pa','or','as']:
    p=f'out/{lang}.jsonl'
    if not os.path.exists(p): continue
    refs=json.load(open(f'{lang}/refs.json'))
    e_t=e_i=n=0;au=asr=0
    for l in open(p):
        r=json.loads(l);f=os.path.basename(r['file']);ref=norm(refs[f+"#raw"])
        e_t+=ed(ref,norm(r['hyp']));e_i+=ed(ref,norm(ic[f]));n+=len(ref);au+=r['audio_s'];asr+=r['asr_s']
    rows.append((lang,e_t/n,e_i/n,n,au/asr));T=[T[0]+e_t,T[1]+e_i,T[2]+n,T[3]+au,T[4]+asr]
    print(f'{lang}\tTinyASR {e_t/n:.3f}\tIndicConformer {e_i/n:.3f}\twords {n}\tTinyASR {au/asr:.0f}x RT')
print(f'ALL\tTinyASR {T[0]/T[2]:.3f}\tIndicConformer {T[1]/T[2]:.3f}\twords {T[2]}\tTinyASR {T[3]/T[4]:.0f}x RT')
