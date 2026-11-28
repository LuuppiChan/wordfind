[![AI:0 ZERO](https://img.shields.io/badge/AI-ZERO-grey?style=flat&logoSize=auto&labelColor=13171f)](https://0rwx.com)

# Wordfind

Simple tool to find words.

<img width="1649" height="1077" alt="Screenshot from 2026-11-28 16-18-23" src="https://github.com/user-attachments/assets/e3c97ff7-a248-4c19-9420-02949c2f9db8" />
(Background not included)

# Super fast

Multithreaded, optimised, memory-efficient and all that good stuff.

- 2.5 million words (all the built-in lists): ~150 MB

# Bunch of filters

- Regex
- Fuzzy match
- Starts with
- Ends with
- Doesn't start with
- Doesn't end with
- Contains
- Doesn't contain
- Sort by
  - Alphabetic
  - Length
  - Random
  - File (order the words were loaded in)
  - None (Skips sorting for speed)
  - Fuzzy (fuzzy score)
- Sort reverse (reverses the sorting)
- Length (from min to max)
- Candidates (How many words to show)
- Is checked
- Is unchecked
- Only alphabetic
- Only lowercase
- First uppercase
- Only vowels
- Only consonants

# Known limitations

## Max words: 4_294_967_295

Though it will definitely lag way before that. This limit exists because of memory optimisations.

# Downloads

Go to the [latest release](https://github.com/LuuppiChan/wordfind/releases/latest) or choose a download quickly from below.

| [Linux](https://github.com/LuuppiChan/wordfind/releases/latest/download/wordfind) | [Windows](https://github.com/LuuppiChan/wordfind/releases/latest/download/wordfind.exe)
---|---

# Building

## 1. Get [rust](https://rust-lang.org/)

## 2. Build

```bash
git clone https://github.com/LuuppiChan/wordfind.git
cd wordfind
cargo build --release
```

The binary is at `target/release/wordfind` or `target/release/wordfind.exe`.
