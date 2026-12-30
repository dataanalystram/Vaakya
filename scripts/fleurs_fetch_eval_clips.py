import json, os, sys, urllib.request, io

import pyarrow.parquet as pq, soundfile as sf
items=json.load(open('reports/data/asr_indic_indic-ctc.json'))['fleurs']['items']
cfg={'mr':'mr_in','hi':'hi_in','te':'te_in','ta':'ta_in','kn':'kn_in','ml':'ml_in','bn':'bn_in','mr':'mr_in','gu':'gu_in','pa':'pa_in','or':'or_in','as':'as_in','ur':'ur_pk'}
out=os.environ.get('FLEURS_DIR','data/fleurs_eval')
for lang,c in cfg.items():
    want={i['file'] for i in items if i['lang']==lang}
    os.makedirs(f'{out}/{lang}',exist_ok=True)
    if os.path.exists(f'{out}/{lang}/refs.json') and os.path.exists(f'{out}/{lang}/.ok2'): continue
    pqf=f'{out}/{c}.parquet'
    if not os.path.exists(pqf):
        urllib.request.urlretrieve(f'https://huggingface.co/api/datasets/google/fleurs/parquet/{c}/test/0.parquet',pqf)
    pf=pq.ParquetFile(pqf)
    refs={}
    for b in pf.iter_batches(batch_size=8):
        if len([k for k in refs if not k.endswith('#raw')])==len(want): break
        for r in b.to_pylist():
            a=r['audio']; name=os.path.basename(a.get('path') or r.get('path') or '')
            if name in want and name not in refs:
                y,sr=sf.read(io.BytesIO(a['bytes']),dtype='float32')
                assert sr==16000,sr
                sf.write(f'{out}/{lang}/{name}',y,16000,subtype='PCM_16')
                refs[name]=r['transcription'] if 'transcription' in r else r.get('raw_transcription')
                refs[name+'#raw']=r.get('raw_transcription')
    json.dump(refs,open(f'{out}/{lang}/refs.json','w'),ensure_ascii=False)
    open(f'{out}/{lang}/.ok2','w').close()
    print(lang,len(want),len([k for k in refs if not k.endswith('#raw')]),flush=True)
    os.remove(pqf)
