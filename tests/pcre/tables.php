<?php
// Reads the Unicode tables of PHP's PCRE off the oracle, black box: which property names \p takes,
// the code points each matches, the caseless sets under iu and iur, the classes under UCP, and
// each code point's behaviour in \X. Every code point is read at once, in one long subject.
ini_set('memory_limit', '1536M');
ini_set('pcre.backtrack_limit', '100000000');

function utf8(int $c): string {
    if ($c < 0x80) return chr($c);
    if ($c < 0x800) return chr(0xC0 | $c >> 6) . chr(0x80 | $c & 0x3F);
    if ($c < 0x10000) return chr(0xE0 | $c >> 12) . chr(0x80 | $c >> 6 & 0x3F) . chr(0x80 | $c & 0x3F);
    return chr(0xF0 | $c >> 18) . chr(0x80 | $c >> 12 & 0x3F) . chr(0x80 | $c >> 6 & 0x3F) . chr(0x80 | $c & 0x3F);
}
// Every code point but the surrogates, in order: a code point's index is its place here.
$S = '';
for ($c = 0; $c <= 0x10FFFF; $c++) {
    if ($c < 0xD800 || $c > 0xDFFF) $S .= utf8($c);
}
function cp_of(int $i): int { return $i < 0xD800 ? $i : $i + 0x800; }
function index_of(int $c): int { return $c < 0xD800 ? $c : $c - 0x800; }
function index_at(int $b): int {
    if ($b < 128) return $b;
    if ($b < 3968) return 128 + intdiv($b - 128, 2);
    if ($b < 188288) return 2048 + intdiv($b - 3968, 3);
    return 63488 + intdiv($b - 188288, 4);
}
function byte_at(int $i): int {
    if ($i < 128) return $i;
    if ($i < 2048) return 128 + ($i - 128) * 2;
    if ($i < 63488) return 3968 + ($i - 2048) * 3;
    return 188288 + ($i - 63488) * 4;
}
// The ranges of code points a pattern's runs cover in $s, a run of $S from index $base.
function runs(string $re, string $s, int $base = 0): string {
    $o = [];
    if (preg_match_all($re, $s, $m, PREG_OFFSET_CAPTURE) === false) {
        fwrite(STDERR, "failed: $re " . preg_last_error_msg() . "\n");
        exit(1);
    }
    foreach ($m[0] as [$t, $at]) {
        $lo = cp_of($base + index_at($at));
        $hi = cp_of($base + index_at($at + strlen($t)) - 1);
        if ($lo < 0xD800 && $hi > 0xDFFF) {
            $o[] = sprintf('%x-%x', $lo, 0xD7FF);
            $lo = 0xE000;
        }
        $o[] = $lo === $hi ? sprintf('%x', $lo) : sprintf('%x-%x', $lo, $hi);
    }
    return implode(' ', $o);
}
function takes(string $name): bool {
    return @preg_match('/\p{' . $name . '}/u', '') !== false;
}

// 1. The names \p takes: every name of up to five letters, and the longer names Unicode gives.
$L = range('a', 'z');
$names = [];
$try = function (string $n) use (&$names) { if (takes($n)) $names[] = $n; };
foreach ($L as $a) {
    $try($a);
    foreach ($L as $b) {
        $try("$a$b");
        foreach ($L as $c) {
            $try("$a$b$c");
            foreach ($L as $d) {
                $try("$a$b$c$d");
                foreach ($L as $e) $try("$a$b$c$d$e");
            }
        }
    }
}
foreach (['l&'] as $n) $try($n);
$long = 'Anatolian_Hieroglyphs Armenian Avestan Balinese Bassa_Vah Bengali Bhaiksuki Bopomofo Brahmi Braille Buginese Canadian_Aboriginal Carian Caucasian_Albanian Chakma Cherokee Chorasmian Common Coptic Cuneiform Cypriot Cypro_Minoan Cyrillic Deseret Devanagari Dives_Akuru Duployan Egyptian_Hieroglyphs Elbasan Elymaic Ethiopic Georgian Glagolitic Gothic Grantha Gujarati Gunjala_Gondi Gurmukhi Hangul Hanifi_Rohingya Hanunoo Hatran Hebrew Hiragana Imperial_Aramaic Inherited Inscriptional_Pahlavi Inscriptional_Parthian Javanese Kaithi Kannada Katakana Kayah_Li Kharoshthi Khitan_Small_Script Khojki Khudawadi Lepcha Linear_A Linear_B Lycian Lydian Mahajani Makasar Malayalam Mandaic Manichaean Marchen Masaram_Gondi Medefaidrin Meetei_Mayek Mende_Kikakui Meroitic_Cursive Meroitic_Hieroglyphs Mongolian Multani Myanmar Nabataean Nag_Mundari Nandinagari New_Tai_Lue Nyiakeng_Puachue_Hmong Ol_Chiki Old_Hungarian Old_Italic Old_North_Arabian Old_Permic Old_Persian Old_Sogdian Old_South_Arabian Old_Turkic Old_Uyghur Osmanya Pahawh_Hmong Palmyrene Pau_Cin_Hau Phags_Pa Phoenician Psalter_Pahlavi Rejang Samaritan Saurashtra Sharada Shavian Siddham SignWriting Sinhala Sogdian Sora_Sompeng Soyombo Sundanese Syloti_Nagri Syriac Tagalog Tagbanwa Tai_Le Tai_Tham Tai_Viet Tangsa Tangut Telugu Thaana Tibetan Tifinagh Tirhuta Ugaritic Vithkuqi Wancho Warang_Citi Yezidi Zanabazar_Square Unknown Katakana_Or_Hiragana Garay Gurung_Khema Kirat_Rai Ol_Onal Sunuwar Todhri Tulu_Tigalari'
    . ' ASCII_Hex_Digit Alphabetic Bidi_Control Bidi_Mirrored Case_Ignorable Changes_When_Casefolded Changes_When_Casemapped Changes_When_Lowercased Changes_When_NFKC_Casefolded Changes_When_Titlecased Changes_When_Uppercased Composition_Exclusion Default_Ignorable_Code_Point Deprecated Diacritic Emoji_Component Emoji_Modifier Emoji_Modifier_Base Emoji_Presentation Extended_Pictographic ExtPict Extender Full_Composition_Exclusion Comp_Ex Grapheme_Base Gr_Base Grapheme_Extend Grapheme_Link Gr_Link Hex_Digit Hyphen IDS_Binary_Operator IDS_Trinary_Operator IDS_Unary_Operator ID_Compat_Math_Start ID_Compat_Math_Continue ID_Continue ID_Start Ideographic Join_Control Logical_Order_Exception Lowercase Noncharacter_Code_Point Other_Alphabetic Other_Default_Ignorable_Code_Point Other_Grapheme_Extend Other_ID_Continue Other_ID_Start Other_Lowercase Other_Math Other_Uppercase Pattern_Syntax Pat_Syn Pattern_White_Space Prepended_Concatenation_Mark Quotation_Mark Radical Regional_Indicator Sentence_Terminal Soft_Dotted Terminal_Punctuation Unified_Ideograph Uppercase Variation_Selector White_Space WSpace XID_Continue XID_Start Expands_On_NFC Expands_On_NFD Expands_On_NFKC Expands_On_NFKD Modifier_Combining_Mark InCB Indic_Conjunct_Break'
    . ' Uppercase_Letter Lowercase_Letter Titlecase_Letter Cased_Letter Modifier_Letter Other_Letter Letter Mark Combining_Mark Nonspacing_Mark Spacing_Mark Enclosing_Mark Number Decimal_Number Letter_Number Other_Number Punctuation Connector_Punctuation Dash_Punctuation Open_Punctuation Close_Punctuation Initial_Punctuation Final_Punctuation Other_Punctuation Symbol Math_Symbol Currency_Symbol Modifier_Symbol Other_Symbol Separator Space_Separator Line_Separator Paragraph_Separator Other Control Format Surrogate Private_Use Unassigned'
    . ' bidial bidian bidib bidibn bidics bidien bidies bidiet bidifsi bidil bidilre bidilri bidilro bidinsm bidion bidipdf bidipdi bidir bidirle bidirli bidirlo bidis bidiws bidicontrol bidimirrored';
foreach (explode(' ', $long) as $n) {
    $n = strtolower(str_replace('_', '', $n));
    if (!in_array($n, $names, true)) $try($n);
}
sort($names);
echo 'names ', implode(' ', $names), "\n";

// 2. What each name matches, bare, and for each script under sc= and scx=.
$sc = [];
foreach ($names as $n) {
    echo 'set ', $n, ' ', runs('/\p{' . $n . '}+/u', $S), "\n";
    if (takes("sc=$n")) $sc[] = $n;
}
foreach ($sc as $n) {
    echo 'set sc=', $n, ' ', runs('/\p{sc=' . $n . '}+/u', $S), "\n";
    echo 'set scx=', $n, ' ', runs('/\p{scx=' . $n . '}+/u', $S), "\n";
}

// 3. The caseless sets. First every code point that matches some other code point under iu:
// within each block of 256, a caseless backreference to a later code point, forwards and back;
// across blocks, each half of every pair of neighbouring blocks matched against the other.
$N = index_of(0x10FFFF) + 1;
function block(int $a, int $b): string {
    global $S;
    return substr($S, byte_at($a), byte_at($b) - byte_at($a));
}
function class_of(int $a, int $b): string {
    $lo = cp_of($a);
    $hi = cp_of($b - 1);
    if ($lo < 0xD800 && $hi > 0xDFFF) return sprintf('[\x{%x}-\x{d7ff}\x{e000}-\x{%x}]', $lo, $hi);
    return sprintf('[\x{%x}-\x{%x}]', $lo, $hi);
}
$P = [];
for ($a = 0; $a < $N; $a += 256) {
    $b = min($a + 256, $N);
    $fwd = block($a, $b);
    $back = '';
    for ($i = $b - 1; $i >= $a; $i--) $back .= utf8(cp_of($i));
    foreach ([$fwd, $back] as $s) {
        preg_match_all('/(.)(?=.*?(?i:\1))/su', $s, $m);
        foreach ($m[1] as $ch) $P[mb_ord($ch, 'UTF-8')] = true;
    }
}
for ($size = 256; $size < $N; $size *= 2) {
    for ($a = 0; $a + $size < $N; $a += 2 * $size) {
        $mid = $a + $size;
        $end = min($a + 2 * $size, $N);
        foreach ([[$a, $mid, $mid, $end], [$mid, $end, $a, $mid]] as [$ca, $cb, $sa, $sb]) {
            preg_match_all('/' . class_of($ca, $cb) . '/iu', block($sa, $sb), $m);
            foreach ($m[0] as $ch) $P[mb_ord($ch, 'UTF-8')] = true;
        }
    }
}
ksort($P);
$P = array_keys($P);
// Then each one's set, read whole over all of them, under iu and under iur.
$PS = '';
$at = [];
foreach ($P as $c) {
    $at[strlen($PS)] = $c;
    $PS .= utf8($c);
}
foreach (['fold' => 'iu', 'foldr' => 'iur'] as $tag => $mods) {
    foreach ($P as $c) {
        preg_match_all(sprintf('/\x{%x}/%s', $c, $mods), $PS, $m, PREG_OFFSET_CAPTURE);
        $o = [];
        foreach ($m[0] as [$t, $off]) $o[] = sprintf('%x', $at[$off]);
        echo $tag, ' ', sprintf('%x', $c), ' ', implode(' ', $o), "\n";
    }
}

// 4. The classes under UCP (u turns it on).
$classes = ['\w', '\W', '\d', '\D', '\s', '\S', '\h', '\H', '\v', '\V'];
foreach (['alpha', 'digit', 'alnum', 'space', 'blank', 'cntrl', 'graph', 'print', 'punct', 'upper', 'lower', 'xdigit', 'word', 'ascii'] as $p) {
    $classes[] = "[:$p:]";
    $classes[] = "[:^$p:]";
}
foreach ($classes as $k) {
    $inner = $k[0] === '[' ? "[$k]" : $k;
    echo 'ucp ', $k, ' ', runs('/' . $inner . '+/u', $S), "\n";
    echo 'ucpi ', $k, ' ', runs('/' . $inner . '+/iu', $S), "\n";
}

// 5. Each code point's behaviour in \X: placed after a line feed between a fixed prefix and a
// fixed suffix, which of the places between its characters \X breaks at, for every code point at
// once, in runs of code points that break alike.
$contexts = [
    'a' => [[0x61], []], 'cr' => [[0x0D], []], 'lf' => [[0x0A], []], 'nul' => [[0x00], []],
    'ext' => [[0x300], []], 'zwj' => [[0x200D], []], 'ri' => [[0x1F1E6], []], 'pre' => [[0x600], []],
    'sm' => [[0x903], []], 'hl' => [[0x1100], []], 'hv' => [[0x1160], []], 'ht' => [[0x11A8], []],
    'lv' => [[0xAC00], []], 'lvt' => [[0xAC01], []], 'ep' => [[0xA9], []],
    '-a' => [[], [0x61]], '-cr' => [[], [0x0D]], '-lf' => [[], [0x0A]], '-nul' => [[], [0x00]],
    '-ext' => [[], [0x300]], '-zwj' => [[], [0x200D]], '-ri' => [[], [0x1F1E6]], '-pre' => [[], [0x600]],
    '-sm' => [[], [0x903]], '-hl' => [[], [0x1100]], '-hv' => [[], [0x1160]], '-ht' => [[], [0x11A8]],
    '-lv' => [[], [0xAC00]], '-lvt' => [[], [0xAC01]], '-ep' => [[], [0xA9]],
    'ri.ri' => [[0x1F1E6, 0x1F1E6], []], 'ep.zwj' => [[0xA9, 0x200D], []],
    'ep.ext.zwj' => [[0xA9, 0x300, 0x200D], []], 'a.zwj' => [[0x61, 0x200D], []],
    'ep-zwj.ep' => [[0xA9], [0x200D, 0xA9]], '-zwj.ep' => [[], [0x200D, 0xA9]],
    'ep.ext' => [[0xA9, 0x300], []], 'ep-ep' => [[0xA9], [0xA9]], 'ri-ri' => [[0x1F1E6], [0x1F1E6]],
];
foreach ($contexts as $name => [$pre, $suf]) {
    $pb = implode('', array_map('utf8', $pre));
    $sb = implode('', array_map('utf8', $suf));
    $width = count($pre) + count($suf);
    $runs = [];
    $last = null;
    $from = 0;
    for ($a = 0; $a < $N; $a += 65536) {
        $b = min($a + 65536, $N);
        $sub = '';
        $starts = [];
        for ($i = $a; $i < $b; $i++) {
            $sub .= "\n" . $pb;
            $starts[] = strlen($sub);
            $sub .= utf8(cp_of($i)) . $sb;
        }
        preg_match_all('/\X/u', $sub, $m);
        $breaks = [];
        $p = 0;
        foreach ($m[0] as $t) {
            $p += strlen($t);
            $breaks[$p] = true;
        }
        foreach ($starts as $k => $at) {
            // The places between the characters after the line feed, prefix, code point, suffix.
            $places = [];
            $q = $at - strlen($pb);
            foreach ($pre as $c) { $q += strlen(utf8($c)); $places[] = $q; }
            $q = $at + strlen(utf8(cp_of($a + $k)));
            $places[] = $q;
            foreach ($suf as $c) { $q += strlen(utf8($c)); $places[] = $q; }
            array_pop($places);
            $bits = '';
            foreach ($places as $x) $bits .= isset($breaks[$x]) ? '1' : '0';
            if ($bits !== $last) {
                if ($last !== null) $runs[] = sprintf('%x-%x:%s', cp_of($from), cp_of($a + $k - 1), $last);
                $last = $bits;
                $from = $a + $k;
            }
        }
    }
    $runs[] = sprintf('%x-%x:%s', cp_of($from), cp_of($N - 1), $last);
    echo 'grapheme ', $name, ' ', implode(' ', $runs), "\n";
}
