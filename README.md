# 🇻🇳 pizza-analysis-vietnamese

Vietnamese text analysis plugin for [INFINI Pizza](https://github.com/pizza-rs/pizza) — dictionary-based compound word tokenization via forward maximum matching.

## Why a dedicated Vietnamese analyzer?

Vietnamese is written in Latin script with spaces between **syllables**, not words. Many Vietnamese words are multi-syllable compounds:

| Syllables | Compound Word | Meaning |
|-----------|--------------|---------|
| `sinh` `viên` | **sinh viên** | student |
| `bệnh` `viện` | **bệnh viện** | hospital |
| `bất` `động` `sản` | **bất động sản** | real estate |
| `trí` `tuệ` `nhân` `tạo` | **trí tuệ nhân tạo** | artificial intelligence |

A standard whitespace tokenizer splits these into individual syllables, losing semantic meaning. This plugin uses **forward maximum matching** against an embedded dictionary of ~400 common compound words (2–4 syllables) to keep compounds intact.

## Components

| Name | Type | Description |
|------|------|-------------|
| `vietnamese_tokenizer` | Tokenizer | Dictionary-based compound word tokenizer |
| `vietnamese_normalization` | TokenFilter | Đ/đ → d normalization + lowercase |
| `vietnamese_stop` | TokenFilter | Extended Vietnamese stop words (200+) |
| `vietnamese` | Analyzer | Full pipeline: tokenize → normalize → stop |

## Examples

### Compound word detection
```
Input:  "Các sinh viên đại học đi bệnh viện"
Tokens: [sinh viên] [đại học] [bệnh viện]  (stop words removed)
```

### Place names
```
Input:  "Tôi sống ở Hà Nội"
Tokens: [sống] [hà nội]  (stop words removed)
```

### Mixed content
```
Input:  "Thị trường bất động sản Việt Nam phát triển"
Tokens: [thị trường] [bất động sản] [việt nam] [phát triển]
```

## Algorithm

1. **Syllable splitting** — split input on whitespace boundaries, strip punctuation
2. **Forward maximum matching** — starting from each unprocessed syllable, try to match the longest sequence (up to 4 syllables) against the dictionary
3. **Normalization** — Đ/đ → d, lowercase
4. **Stop word removal** — remove function words, pronouns, particles

## Dictionary Coverage

The embedded dictionary covers common compounds across:
- People & relationships (gia đình, con gái, ...)
- Education (sinh viên, đại học, giáo viên, ...)
- Government & politics (chính phủ, quốc hội, ...)
- Healthcare (bệnh viện, bác sĩ, ...)
- Economy & business (kinh tế, ngân hàng, ...)
- Technology (máy tính, phần mềm, ...)
- Geography & places (Hà Nội, Đà Nẵng, ...)
- And more...

Single-syllable words don't need dictionary lookup — they're naturally space-delimited and pass through unchanged.

## License

MIT
