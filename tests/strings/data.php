<?php
// The tables of whp's HTML entity functions, read off PHP itself: the charsets PHP takes without
// mbstring and their names, each charset's and doctype's translation tables in PHP's order, the
// code points numeric references decode to and those ENT_DISALLOWED replaces, and the bytes each
// code point decodes to in each charset but UTF-8; short.php and built.php read the entity names.
// inner-warren's docs/plans/whp/strings.nu writes it to
// whp/src/strings/entities.txt. Every string is written as hex.
$doctypes = [ENT_HTML401, ENT_XML1, ENT_XHTML, ENT_HTML5];
echo "version ", PHP_VERSION, "\n";

// The charsets: every spelling the manual names, in three cases; each one PHP takes without a
// warning, with a signature of what it does, which strings.nu groups.
$warned = false;
set_error_handler(function () use (&$warned) { $warned = true; return true; });
$spellings = ['UTF-8', 'ISO-8859-1', 'ISO8859-1', 'ISO-8859-5', 'ISO8859-5', 'ISO-8859-15',
    'ISO8859-15', 'cp866', 'ibm866', '866', 'cp1251', 'Windows-1251', 'win-1251', '1251',
    'cp1252', 'Windows-1252', '1252', 'KOI8-R', 'koi8-ru', 'koi8r', 'BIG5', '950', 'GB2312',
    '936', 'BIG5-HKSCS', 'Shift_JIS', 'SJIS', 'SJIS-win', 'cp932', '932', 'EUC-JP', 'EUCJP',
    'eucJP-win', 'MacRoman'];
$probe = '';
for ($cp = 0x20; $cp < 0x3000; $cp++) $probe .= "&#$cp;";
$bytes = '';
for ($b = 0; $b < 256; $b++) $bytes .= chr($b) . chr($b) . "\x40" . chr($b) . "\xa1" . chr($b) . "\x8e" . chr($b) . "\x8f\xa1" . chr($b);
foreach ($spellings as $s) {
    foreach (array_unique([$s, strtolower($s), strtoupper($s)]) as $n) {
        $warned = false;
        $sig = md5(serialize(get_html_translation_table(HTML_ENTITIES, ENT_QUOTES | ENT_HTML5, $n))
            . html_entity_decode($probe, ENT_QUOTES | ENT_HTML5, $n)
            . htmlspecialchars($bytes, ENT_QUOTES | ENT_SUBSTITUTE, $n));
        if (!$warned) echo "charset ", bin2hex($n), " $sig\n";
    }
}
restore_error_handler();

$canon = ['UTF-8', 'ISO-8859-1', 'ISO-8859-5', 'ISO-8859-15', 'cp866', 'cp1251', 'cp1252',
    'KOI8-R', 'BIG5', 'GB2312', 'BIG5-HKSCS', 'Shift_JIS', 'EUC-JP', 'MacRoman'];
$single = ['ISO-8859-1', 'ISO-8859-5', 'ISO-8859-15', 'cp866', 'cp1251', 'cp1252', 'KOI8-R', 'MacRoman'];

// Each charset's and doctype's tables, ENT_QUOTES, in PHP's order: HTML_ENTITIES's, then
// HTML_SPECIALCHARS's.
foreach ($canon as $cs) foreach ($doctypes as $d) {
    foreach (get_html_translation_table(HTML_ENTITIES, ENT_QUOTES | $d, $cs) as $k => $v) {
        echo "table $cs $d ", bin2hex((string) $k), " ", bin2hex($v), "\n";
    }
    foreach (get_html_translation_table(HTML_SPECIALCHARS, ENT_QUOTES | $d, $cs) as $k => $v) {
        echo "special $cs $d ", bin2hex((string) $k), " ", bin2hex($v), "\n";
    }
}

// The code points a numeric reference decodes to in UTF-8, per doctype, as ranges.
function ranges(callable $f, int $lo, int $hi): string {
    $out = []; $start = null;
    for ($i = $lo; $i <= $hi + 1; $i++) {
        $in = $i <= $hi && $f($i);
        if ($in && $start === null) $start = $i;
        if (!$in && $start !== null) { $out[] = dechex($start) . '-' . dechex($i - 1); $start = null; }
    }
    return implode(' ', $out);
}
foreach ($doctypes as $d) {
    echo "numeric $d ", ranges(function ($cp) use ($d) {
        $s = '&#x' . dechex($cp) . ';';
        return html_entity_decode($s, ENT_QUOTES | $d, 'UTF-8') === mb_chr($cp, 'UTF-8');
    }, 0, 0x10FFFF), "\n";
    echo "disallowed $d ", ranges(function ($cp) use ($d) {
        if ($cp >= 0xD800 && $cp <= 0xDFFF) return false;
        $c = mb_chr($cp, 'UTF-8');
        return $cp !== 0xFFFD && htmlspecialchars($c, ENT_NOQUOTES | ENT_DISALLOWED | $d, 'UTF-8') === "\u{FFFD}";
    }, 0, 0x10FFFF), "\n";
    // The numeric references left as they are where PHP does not encode twice, without
    // ENT_DISALLOWED and with it.
    foreach (['kept' => 0, 'kept-allowed' => ENT_DISALLOWED] as $tag => $x) {
        echo "$tag $d ", ranges(function ($cp) use ($d, $x) {
            $s = '&#x' . dechex($cp) . ';';
            return htmlspecialchars($s, ENT_NOQUOTES | $x | $d, 'UTF-8', false) === $s;
        }, 0, 0x10FFFF), "\n";
    }
}

// Each single-byte charset, by name, and the bytes ENT_DISALLOWED replaces in it, per doctype.
foreach ($single as $cs) {
    echo "single $cs\n";
    foreach ($doctypes as $d) {
        echo "disallowed-bytes $cs $d ", ranges(function ($b) use ($cs, $d) {
            return htmlspecialchars(chr($b), ENT_NOQUOTES | ENT_DISALLOWED | $d, $cs) === '&#xFFFD;';
        }, 0, 255), "\n";
        echo "disallowed-entity-bytes $cs $d ", ranges(function ($b) use ($cs, $d) {
            return htmlentities(chr($b), ENT_NOQUOTES | ENT_DISALLOWED | $d, $cs) === '&#xFFFD;';
        }, 0, 255), "\n";
    }
}

// Each charset but UTF-8: the bytes each code point a numeric reference names decodes to, under
// any doctype; past U+FFFF, every 256th code point, which none decodes.
foreach (array_slice($canon, 1) as $cs) {
    $pairs = [];
    for ($cp = 0; $cp <= 0xFFFF; $cp++) {
        $s = '&#x' . dechex($cp) . ';';
        foreach ($doctypes as $d) {
            $r = html_entity_decode($s, ENT_QUOTES | $d, $cs);
            if ($r !== $s) { $pairs[] = dechex($cp) . ':' . bin2hex($r); break; }
        }
    }
    for ($cp = 0x10000; $cp <= 0x10FFFF; $cp += 0x100) {
        $s = '&#x' . dechex($cp) . ';';
        foreach ($doctypes as $d) if (html_entity_decode($s, ENT_QUOTES | $d, $cs) !== $s) $pairs[] = dechex($cp) . ':?';
    }
    echo "bytes $cs ", implode(' ', $pairs), "\n";
}

echo "end\n";
