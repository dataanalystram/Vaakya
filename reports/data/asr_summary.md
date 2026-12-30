### WER / CER per clip (lower is better)

| clip | lang | tiny WER / CER | base WER / CER | small-q5_1 WER / CER | large-v3-turbo-q5_0 WER / CER |
|---|---|---|---|---|---|
| espeak_en.wav | en | 0.19 / 0.03 | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| espeak_hi.wav | hi | 1.00 / 1.03 | 1.00 / 1.00 | 0.69 / 0.39 | 0.69 / 0.48 |
| espeak_mr.wav | mr | 1.00 / 0.92 | 1.00 / 0.92 | 1.00 / 0.96 | 0.55 / 0.36 |
| espeak_bn.wav | bn | 1.00 / 0.96 | 1.00 / 0.88 | 1.00 / 1.00 | 1.00 / 0.96 |
| espeak_pa.wav | pa | 1.00 / 0.73 | 1.00 / 0.93 | 1.00 / 0.93 | 1.12 / 2.13 |
| espeak_gu.wav | gu | 1.00 / 1.07 | 1.00 / 1.21 | 1.00 / 1.00 | 1.00 / 1.00 |
| espeak_or.wav | or | 1.00 / 0.94 | 1.00 / 1.00 | 4.00 / 9.88 | 1.00 / 1.19 |
| espeak_ta.wav | ta | 0.72 / 0.43 | 0.50 / 0.30 | 0.39 / 0.30 | 0.33 / 0.30 |
| espeak_te.wav | te | 1.00 / 0.90 | 1.12 / 0.71 | 0.94 / 0.90 | 0.88 / 0.71 |
| espeak_kn.wav | kn | 1.00 / 0.96 | 1.00 / 0.96 | 1.00 / 0.96 | 1.00 / 0.96 |
| espeak_ml.wav | ml | 1.00 / 0.91 | 1.10 / 0.77 | 1.00 / 1.00 | 1.00 / 1.27 |
| espeak_ur.wav | ur | 1.00 / 0.62 | 0.83 / 0.46 | 0.67 / 0.38 | 1.00 / 0.67 |
| trim_fixture_en.wav | en | 0.04 / 0.03 | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 |
| venus_transiens_librivox.ogg | en | 0.33 / 0.28 | 0.35 / 0.30 | 0.29 / 0.26 | 0.24 / 0.23 |

### Speed on this box (2 vCPU aarch64, 2 threads, release build; RTF = audio seconds per compute second)

| model | total audio s | total ASR s | aggregate RTF (x realtime) | RTF on 74.8 s LibriVox clip | RTF on <=7 s clips (median) |
|---|---|---|---|---|---|
| tiny | 129.1 | 18.8 | 6.87 | 21.37 | 3.0 |
| base | 129.1 | 43.6 | 2.96 | 10.54 | 1.36 |
| small-q5_1 | 129.1 | 236.9 | 0.54 | 2.54 | 0.21 |
| large-v3-turbo-q5_0 | 129.1 | 800.3 | 0.16 | 0.42 | 0.07 |

### Word-onset error on the synthetic trim fixture / LibriVox poem-span WER

| model | onset err mean (ms) | segments matched | LibriVox WER full | LibriVox WER poem span |
|---|---|---|---|---|
| tiny | 186 | 2/5 | 0.33 | 0.088 |
| base | 418 | 3/5 | 0.352 | 0.11 |
| small-q5_1 | 438 | 3/5 | 0.286 | 0.044 |
| large-v3-turbo-q5_0 | 498 | 3/5 | 0.242 | 0.022 |

### Hypotheses (Indic espeak clips)

- espeak_hi.wav [tiny]: AIMO SOMBERFUTA, Shahei. MENGARRA HAFU.
- espeak_hi.wav [base]: آئے موصم بھو پوٹھا شاہے میکن شاہ رہا حو
- espeak_hi.wav [small-q5_1]: आई मोँ सम्ब भुद़़़़़़े, मेंगर जारखागु।
- espeak_hi.wav [large-v3-turbo-q5_0]: आप मोसम बफटा शाहे में आप आपाव।
- espeak_mr.wav [tiny]: Mahama Hitahi, Ape no Yametu.
- espeak_mr.wav [base]: مغاما فتحاقی, اپنود يا ميطو.
- espeak_mr.wav [small-q5_1]: ...malamākītākī. Apayu jāme tu.
- espeak_mr.wav [large-v3-turbo-q5_0]: मला माहितागी, आपयो धेटू
- espeak_bn.wav [tiny]: Du Mi Kemo na cho, amin na da ti.
- espeak_bn.wav [base]: tumi ke mo hacho, amimara.t.
- espeak_bn.wav [small-q5_1]: приветTV
- espeak_bn.wav [large-v3-turbo-q5_0]: 合my kemola zo,� hot gibt' ár ju
- espeak_pa.wav [tiny]: P.H.L.T.K.
- espeak_pa.wav [base]: ihaalhe matikha
- espeak_pa.wav [small-q5_1]: ̞wow tienen
- espeak_pa.wav [large-v3-turbo-q5_0]: antibody iphоль Hot ཅོ ཅོན ད interim hot
- espeak_gu.wav [tiny]: Kento. Fumajama. Su.
- espeak_gu.wav [base]: kinsho fumadama suu.
- espeak_gu.wav [small-q5_1]: ?kiṃ so charger so
- espeak_gu.wav [large-v3-turbo-q5_0]: cheating...
- espeak_or.wav [tiny]: Where Head
- espeak_or.wav [base]: (Mumumuki) (Mumumaka)
- espeak_or.wav [small-q5_1]: {\ Marketing Finst Zoo User republican NTC Group Ray Manurli {\ Nobody Note De ende} {\ Copyright adherent ان fianc 意思 developing 70% 屏幕 17% Hä 그게 ぇ Asiangebeniz acord isacteds
- espeak_or.wav [large-v3-turbo-q5_0]: Mubolochi. Tumonacono.
- espeak_ta.wav [tiny]: அன்னவிடுக்கு போல் என்று அம்மா நல்லாயிருக்குத்து...
- espeak_ta.wav [base]: அம்மீட்டுக்குபோமேன்... ரும்பமலாயிருக்கும்...
- espeak_ta.wav [small-q5_1]: நான் வீட்டுக்குப் போகின்று, ரொம்பானல் லியிக்குக்கு.
- espeak_ta.wav [large-v3-turbo-q5_0]: நான் விட்டுக்கு போன் வண்டும் நலைக்கு
- espeak_te.wav [tiny]: ndi ki me duhādu ndi. chaa maagu di.
- espeak_te.wav [base]: நணنும் பிக்கிமேல் தும்மானும் چாரா்பா தும்பி
- espeak_te.wav [small-q5_1]: చ gemeinsదిరా్సితో控ఔంచుblingసి మపరిసానిగైరి ండి.
- espeak_te.wav [large-v3-turbo-q5_0]: ిరా్వాడ్anhి శ్రాలా తరా్తతి.
- espeak_kn.wav [tiny]: 老千哈给丝你 忽茶一大
- espeak_kn.wav [base]: だוח Hani
- espeak_kn.wav [small-q5_1]: 4,0FE
- espeak_kn.wav [large-v3-turbo-q5_0]: han u cen ha gittini. Ōta a įtā.
- espeak_ml.wav [tiny]: 也禁止了,也安, Malam.
- espeak_ml.wav [base]: நே لிக்கு ஆள் ஏல் ஏல் ஓர் மாலாம்
- espeak_ml.wav [small-q5_1]: ún
- espeak_ml.wav [large-v3-turbo-q5_0]: إلي عريلغ, ngoan wannP automobile
- espeak_ur.wav [tiny]: اپکے سے پہمیٹیگ ہونکہ
- espeak_ur.wav [base]: آپ کے سیتے میٹیگ اون
- espeak_ur.wav [small-q5_1]: آپ کیسے ہے؟ مردیک حون!
- espeak_ur.wav [large-v3-turbo-q5_0]: اب کے سئے مردی کھون
