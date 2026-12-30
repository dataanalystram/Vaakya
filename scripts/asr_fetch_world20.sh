#!/bin/bash
# session 4: extend FLEURS world test subsets from 5 to 20 utterances/lang (first 20 distinct sentences, tar order;
# superset of the earlier 5). One process per language so a failure loses one language only.
cd "$(dirname "$0")"
L=../logs/asr_fleurs_world20_fetch.log
for c in en_us es_419 fr_fr de_de pt_br ar_eg cmn_hans_cn ja_jp ko_kr ru_ru id_id tr_tr vi_vn; do
  echo "=== $(date -u +%H:%M:%S) $c" >> $L
  python3 fetch_fleurs.py $c:20:test:fleurs_world >> $L 2>&1 || echo "FAIL $c" >> $L
done
echo "=== FETCH DONE $(date -u +%H:%M:%S)" >> $L
