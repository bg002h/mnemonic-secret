# The ms1 format

This is the text of the format: what is on a plate and how it is read. The other `SPEC_ms_*.md` files in this directory tell how the format came to be. Where one of them says something else about the plate, this text is right.

`crates/ms-codec/tests/format_spec.rs` compares the tables, the reader and the examples below with the program.

## 1. The string

A plate carries `ms1` and then the data characters. The alphabet is that of BIP-173 and BIP-93; the value of a character is its place in this row, counted from 0:

    qpzry9x8gf2tvdw0s3jn54khce6mua7l

A string is all lower case or all upper case, never both. Spaces, hyphens and commas between groups of characters are not part of it.

| characters after `ms1` | field | value |
|---|---|---|
| 1 | threshold | `0`: this plate holds the whole secret (a single). `2` to `9`: this plate is a share, and that many shares give the secret |
| 4 | identifier | on a single `entr` or `hash`, see section 2. On a share four random characters, the same on every share of one set |
| 1 | index | on a single `s`. On a share any other character, different on each share of the set |
| the rest | content | section 2 |
| the last 13 | checksum | section 3 |

## 2. The content

Write each content character as its value in 5 bits, highest bit first, and cut the row of bits into bytes. Up to 4 bits are left over at the end.

A writer MUST write the left-over bits as 0 in a single, and in the secret of a share set. On a share they are random. A reader reads the plate whatever they are, and says so when they are not 0 in a single or in the recovered secret: another program made the plate, a correction went wrong, or shares of two sets were mixed. `ms decode`, `ms inspect`, `ms verify`, `ms repair`, `ms derive`, `ms hashlock` and `ms combine` say it on standard error, and `ms inspect --json` has the field `leftover_bits_zero`.

The top 5 bits of the first byte are the version, the low 3 bits are the kind. This text is version 0. A reader refuses every other version, and every kind that is not in this table.

| first byte | kind | identifier on a single | after the first byte | characters of the whole string |
|---|---|---|---|---|
| `0x00` | entr | `entr` | 16, 20, 24, 28 or 32 bytes of BIP-39 entropy | 50, 56, 62, 69, 75 |
| `0x02` | mnem | `entr` | one language byte, then 16, 20, 24, 28 or 32 bytes of BIP-39 entropy | 51, 58, 64, 70, 77 |
| `0x03` | preimage | `hash` | 32 bytes, a hashlock preimage | 75 |

A single whose identifier does not fit its kind is refused. So is every other length. The identifier of a share says nothing about the kind.

The language byte is the number of a BIP-39 word list:

| number | language | file in the BIP-39 directory |
|---|---|---|
| 0 | english | english.txt |
| 1 | japanese | japanese.txt |
| 2 | korean | korean.txt |
| 3 | spanish | spanish.txt |
| 4 | chinese-simplified | chinese_simplified.txt |
| 5 | chinese-traditional | chinese_traditional.txt |
| 6 | french | french.txt |
| 7 | italian | italian.txt |
| 8 | czech | czech.txt |
| 9 | portuguese | portuguese.txt |

A reader refuses every other number.

What to do with the value:

- entr and mnem: BIP-39 makes the words from the entropy and the word list, and the wallet from the words and the passphrase. An entr plate does not say its language: `ms` makes one from an English phrase or from hex. No plate says whether there is a passphrase.
- preimage: the value is what a script asks for in `sha256()`, `hash256()`, `ripemd160()` or `hash160()`. The plate does not say which. It is never the entropy of a wallet.

## 3. The checksum

It is the regular (13 character) checksum of BIP-93. `polymod` in section 5 over all data characters, the checksum included, must give `0x10ce0795c2fd1e62a`.

It finds every change of up to 8 characters. `ms-codec` puts up to 4 wrong characters right, or fills up to 8 unreadable characters that are typed as `?`, but not both on one plate.

With more wrong characters than that, the corrected string can be another valid plate. Of 1500000 random plates with 5 wrong characters, 46 were corrected to another valid string and 11 of these were read as another secret. So a corrected plate is a guess: compare the wallet with an address or an extended public key that was written down elsewhere.

## 4. Shares

The shares are those of BIP-93. Each character of a share, the checksum included, is a value of one polynomial over GF(32) at the index of that share; the secret is its value at `s`. Section 5 has the arithmetic.

- Every share of a set has the same threshold, identifier and length, and no index comes twice.
- Take as many shares as the threshold says. If there are more, each of the others must fit the same polynomial, or the set is refused.
- The recovered string must have a right checksum. Its content is read by section 2.
- A plate with a threshold of `2` to `9` and the index `s` is the secret itself. It is not a share and is refused among shares.

With exactly as many shares as the threshold says, a share of another set with the same identifier is not always found. Of 10000 such mixtures of 50 characters 36 were read as a secret that neither set holds, of 10000 of 75 characters 69. The left-over bits show most of these, not all: they were not 0 in 35 of the 36 and in 39 of the 69. The identifier is 20 random bits, so two sets seldom have the same one; keep them apart all the same.

## 5. A reader

This program reads plates, with nothing but Python. Save it as `reader.py`, start `python3 reader.py`, type one plate on each line and end with Ctrl-D. It prints the kind, the language number or `-`, and the value in hex, and a note when the left-over bits are not 0. Use a computer that is not on a network, and do not put a plate on the command line: the shell keeps it.

```python
import sys

ALPHABET = "qpzry9x8gf2tvdw0s3jn54khce6mua7l"
TARGET = 0x10ce0795c2fd1e62a
GENERATOR = [0x19dc500ce73fde210, 0x1bfae00def77fe529, 0x1fbd920fffe7bee52,
             0x1739640bdeee3fdad, 0x07729a039cfc75f5a]


def polymod(values):
    r = 0x23181b3
    for v in values:
        top = r >> 60
        r = (r & 0x0fffffffffffffff) << 5 ^ v
        for i in range(5):
            if top >> i & 1:
                r ^= GENERATOR[i]
    return r


def multiply(a, b):
    r = 0
    for i in range(5):
        if b >> i & 1:
            r ^= a
        a = a << 1 ^ (41 if a & 16 else 0)
    return r


def inverse(a):
    return next(b for b in range(1, 32) if multiply(a, b) == 1)


def value_at(shares, x):
    out = [0] * len(shares[0])
    for a in shares:
        weight = 1
        for b in shares:
            if a[5] != b[5]:
                weight = multiply(weight, multiply(x ^ b[5], inverse(a[5] ^ b[5])))
        out = [o ^ multiply(weight, v) for o, v in zip(out, a)]
    return out


def data_of(plate):
    text = "".join(c for c in plate if not c.isspace() and c not in "-,")
    if not text.isascii() or text not in (text.lower(), text.upper()):
        sys.exit("refused: two cases, or a foreign character")
    text = text.lower()
    if not text.startswith("ms1") or any(c not in ALPHABET for c in text[3:]):
        sys.exit("refused: not an ms1 string")
    if len(text) not in (50, 51, 56, 58, 62, 64, 69, 70, 75, 77):
        sys.exit("refused: length")
    data = [ALPHABET.index(c) for c in text[3:]]
    if polymod(data) != TARGET:
        sys.exit("refused: checksum")
    return data


def recover(shares, needed):
    if any(s[:5] != shares[0][:5] or len(s) != len(shares[0]) for s in shares):
        sys.exit("refused: not one set")
    places = [s[5] for s in shares]
    if len(set(places)) != len(places) or ALPHABET.index("s") in places:
        sys.exit("refused: index")
    if len(shares) < needed:
        sys.exit("refused: too few shares")
    if any(value_at(shares[:needed], s[5]) != s for s in shares):
        sys.exit("refused: a share of another set")
    secret = value_at(shares[:needed], ALPHABET.index("s"))
    if polymod(secret) != TARGET:
        sys.exit("refused: checksum of the secret")
    return secret


def read(plates):
    all_data = [data_of(p) for p in plates]
    threshold = ALPHABET[all_data[0][0]]
    if threshold == "0":
        data = all_data[0]
        if len(plates) != 1 or ALPHABET[data[5]] != "s":
            sys.exit("refused: not one single")
        identifier = "".join(ALPHABET[v] for v in data[1:5])
    elif threshold in "23456789":
        data, identifier = recover(all_data, int(threshold)), None
    else:
        sys.exit("refused: threshold")
    bits = "".join(format(v, "05b") for v in data[6:-13])
    content = bytes(int(bits[i:i + 8], 2) for i in range(0, len(bits) - 7, 8))
    if "1" in bits[len(bits) // 8 * 8:]:
        print("note: the left-over bits are not 0", file=sys.stderr)
    first, language, value = content[0], "-", content[1:]
    if first >> 3 != 0:
        sys.exit("refused: version %d" % (first >> 3))
    if first not in (0, 2, 3):
        sys.exit("refused: kind %d" % first)
    if identifier not in (None, "hash" if first == 3 else "entr"):
        sys.exit("refused: the identifier does not fit the kind")
    if first == 2:
        language, value = value[0], value[1:]
        if language > 9:
            sys.exit("refused: language %d" % language)
    if len(value) not in ((32,) if first == 3 else (16, 20, 24, 28, 32)):
        sys.exit("refused: length of the value")
    return {0: "entr", 2: "mnem", 3: "preimage"}[first], language, value.hex()


print(*read([line for line in sys.stdin if line.strip()]))
```

## 6. Not a BIP-93 master seed

ms1 has the prefix, the checksum and the shares of BIP-93, but another content: BIP-93 puts the bytes of a BIP-32 master seed there, ms1 puts a first byte and then BIP-39 entropy or a preimage.

BIP-93 since August 2026 allows only strings of 48, 54, 61, 67, 74 or 127 characters. No ms1 plate has such a length, so a program of that text refuses every ms1 plate, and `ms` refuses every BIP-93 master seed.

A program of the earlier text of BIP-93 takes every ms1 plate as a master seed and shows another wallet, without an error. Never restore an ms1 plate with a program that is not made for ms1.

## 7. Examples

Read each row and compare.

| plates | kind | language | value (hex) |
|---|---|---|---|
| `ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f` | entr | - | `00000000000000000000000000000000` |
| `ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqke34pjrgn5p6k` | entr | - | `0000000000000000000000000000000000000000` |
| `ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqsqgw5k4rjyhy0` | entr | - | `000000000000000000000000000000000000000000000000` |
| `ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqkt649dq594pyz` | entr | - | `00000000000000000000000000000000000000000000000000000000` |
| `ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqcwugpdxtfme2w` | entr | - | `0000000000000000000000000000000000000000000000000000000000000000` |
| `ms10entrsqqqjx3t83x4ummcpydzk0zdtehhszg69vucrgd4pcjx3kkj` | entr | - | `0123456789abcdef0123456789abcdef01234567` |
| `ms10entrsqgqqxzs3rq0jvtf58dpyj5zhtejkc6mwylgwv5wk5m` | mnem | english | `030a11181f262d343b424950575e656c` |
| `ms10entrsqgqsgzcjryszwt3483p5552ctanx6arms2ysrr753y6acah33` | mnem | japanese | `040b121920272e353c434a51585f666d747b8289` |
| `ms10entrsqgpq2rqnrgsjstek84zyk5jevpnkuatusw9frxyl5c384av58ejxwat` | mnem | korean | `050c131a21282f363d444b525960676e757c838a91989fa6` |
| `ms10entrsqgpsvrg5rv3zjvph8ez5c566v95x7anasj9e9xdq57htt0xrefeknm6f26jkn` | mnem | spanish | `060d141b222930373e454c535a61686f767d848b9299a0a7aeb5bcc3` |
| `ms10entrsqgzqwrs4rs3j5vfc8ary64zmvf5hqam7skxf8x4p4zhmd0wye0fdncq60pfvuxc2w546` | mnem | chinese-simplified | `070e151c232a31383f464d545b626970777e858c939aa1a8afb6bdc4cbd2d9e0` |
| `ms10entrsqgzssrckr5jzkv3egpr5u42uvd48z8e4fvvrfaqexc` | mnem | chinese-traditional | `080f161d242b323940474e555c636a71` |
| `ms10entrsqgrqjyqhrcjjcve6g9yy74jav34hy7vqs78q60rh40zcyssws` | mnem | french | `0910171e252c333a41484f565d646b727980878e` |
| `ms10entrsqgrs5ygcrunz6dpmgfy4q467v4k8x75p3z8ed8dy4v840eenez3jksl` | mnem | italian | `0a11181f262d343b424950575e656c737a81888f969da4ab` |
| `ms10entrsqgyqkyseyqnjudfugd99zkzlvekhg7uz3xgf08494jem4swg3tslmx5ve0a85` | mnem | czech | `0b121920272e353c434a51585f666d747b828990979ea5acb3bac1c8` |
| `ms10entrsqgyscyc6yy5z7d3ag394yktqvah82lyr32ge38ax4k6thskf6rtaaegx75pe5hdvh2gm` | mnem | portuguese | `0c131a21282f363d444b525960676e757c838a91989fa6adb4bbc2c9d0d7dee5` |
| `ms10hashsqw46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46kzv2ncy60u7z9c` | preimage | - | `abababababababababababababababababababababababababababababababab` |
| `ms12wrlrq376kccjhm76fwn45fvtdqcnkwuzsct7fzx4xcwnar` `ms12wrlrpxphg4ulgqlhmdspckf34cuglgc6s9756ggz8g0069` | entr | - | `abababababababababababababababab` |
| `ms1387vdqld6d3xn8h4xxd336x33jhq9p2p8c3cn2gmcych5p6hq49f2egdngg0ye0672pqqtel` `ms1387vdpuhktrj60gtjcl3ltueq7xldn3mreks4xw2zwdmacran34m8vh4q4yx35c2v6fgcu0s` `ms1387vdzm7uhdh9zql8kznw4daw4lfn3spxxx3e4vs6nnact56nykc23d2kn4p4mksuq9f64f9` | entr | - | `5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c` |
| `ms123gs3qr3tdd6dckqv9tjw50evdw80amf5mukr2233pwfwzh2` `ms123gs3psjva7rr4rf5phln8en5awhyvxze9c9neda9fe4d0lc` | mnem | japanese | `77777777777777777777777777777777` |
| `ms127k3mapvfpjgp89c6ncs6229v97endw3ac9zvsj702tt9nhtqu3n7kmhjwhj2lhrenrceqjm` `ms127k3mckuvyhuwdl5cpv9v33lqtpa9czty5d85g0jkgl2aedsasr9gusdpqln2hdqy84j3jqp` | preimage | - | `c8cfd6dde4ebf2f900070e151c232a31383f464d545b626970777e858c939aa1` |

These read as the row says, and their left-over bits are not 0, which a reader says.

| plates with other left-over bits | kind | language | value (hex) |
|---|---|---|---|
| `ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqq0jxvnxfh2spfc0` | entr | - | `00000000000000000000000000000000` |
| `ms10entrsqgrqjyqhrcjjcve6g9yy74jav34hy7vqs789uryk4fy7uunvj` | mnem | french | `0910171e252c333a41484f565d646b727980878e` |
| `ms10hashsqw46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46hmhmmcarkr964g` | preimage | - | `abababababababababababababababababababababababababababababababab` |
| `ms12wrlrqfp7r55g28st4zp7l39aqhhtfyngfgsxdcr0sn2kp4` `ms12wrlrptjeq8w4ur23clxd5mzfsh79vn6pg0ujyz2nyn70s5` | entr | - | `abababababababababababababababab` |

Each of these must be refused.

| plates | refused because |
|---|---|
| `ms10entrspqzscyc6yy5z7d3ag394yktqvahq7e0vkxh7ra6sz` | version 1 |
| `ms10entrsqyzscyc6yy5z7d3ag394yktqvahqe0dxtc2cyppte` | kind 1 |
| `ms10entrsqg9q2rqnrgsjstek84zyk5jevpnkuym8w4c3vwkatn` | language 10 |
| `ms10hashsqqzscyc6yy5z7d3ag394yktqvah82lyr32ge38ax4k6thskf6rtau0y9372x09e3mq` | the identifier `hash` on a seed |
| `ms10entrsqvzscyc6yy5z7d3ag394yktqvah82lyr32ge38ax4k6thskf6rtauqy76fq02wpupc` | the identifier `entr` on a preimage |
| `ms10testsqqzscyc6yy5z7d3ag394yktqvahqvfwyullahsmen` | the identifier is not `entr` or `hash` |
| `ms10entrsqqzscyc6yy5z7d3ag394yktqvah82yk22q4dnrmsce` | 17 bytes of entropy |
| `ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw` | a BIP-93 master seed (its test vector 1), not an ms1 plate |
| `ms12wrlrq376kccjhm76fwn45fvtdqcnkwuzsct7fzx4xcwnar` `ms12m0ykpq6n73hkyuu02zk4lssk3n8dlc0asynh564p8ca38r` | two shares of different sets |
| `ms12wrlrq376kccjhm76fwn45fvtdqcnkwuzsct7fzx4xcwnar` | one share of two |
