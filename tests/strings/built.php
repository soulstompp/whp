<?php
// The entity names of more than five characters each doctype decodes, read off PHP itself:
// those the translation tables write, then names built from the parts of those found (one part,
// two, one with one or two letters or digits before or after it, or three words),
// until a round finds none. short.php tries every shorter name. inner-warren's
// docs/plans/whp/strings.nu writes them beside data.php's tables. Every string is written as hex.
$doctypes = [ENT_HTML401, ENT_XML1, ENT_XHTML, ENT_HTML5];
$found = [];

// The names among `$names` some doctype decodes, tried a batch at a time.
function try_names(array $names): int {
    global $doctypes, $found;
    $hits = 0;
    foreach (array_chunk($names, 512) as $chunk) {
        $batch = '&' . implode(';&', $chunk) . ';';
        foreach ($doctypes as $d) {
            if (html_entity_decode($batch, ENT_QUOTES | $d, 'UTF-8') === $batch) continue;
            foreach ($chunk as $n) {
                $s = "&$n;";
                $r = html_entity_decode($s, ENT_QUOTES | $d, 'UTF-8');
                if ($r === $s) continue;
                if (!isset($found[$n])) $hits++;
                $found[$n][$d] = $r;
            }
        }
    }
    return $hits;
}

$written = [];
foreach ($doctypes as $d) foreach (get_html_translation_table(HTML_ENTITIES, ENT_QUOTES | $d, 'UTF-8') as $v) {
    $n = substr($v, 1, -1);
    if (ctype_alnum($n)) $written[$n] = 1;
}
$written = array_map('strval', array_keys($written));
try_names(array_values(array_filter($written, fn($n) => strlen($n) > 5)));
$known = array_flip($written);

// The parts of the names: each run of a capital and small letters, of small letters and of
// digits, small and capitalised, and each name whole and in small letters; and the capitalised
// words alone, which make names of three words, capitalised or in small letters.
function parts(array $names): array {
    $parts = []; $words = [];
    foreach ($names as $n) {
        $n = (string) $n;
        preg_match_all('/[A-Z][a-z]*|[a-z]+|[0-9]+/', $n, $m);
        foreach ($m[0] as $p) {
            $parts[$p] = 1; $parts[strtolower($p)] = 1; $parts[ucfirst(strtolower($p))] = 1;
            if (strlen($p) > 1 && ctype_upper($p[0])) $words[$p] = 1;
        }
        $parts[$n] = 1; $parts[strtolower($n)] = 1;
    }
    return [array_map('strval', array_keys($parts)), array_map('strval', array_keys($words))];
}

// Every one or two letters and digits, set before or after a part.
$alnum = str_split('abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789');
$affixes = $alnum;
foreach ($alnum as $x) foreach ($alnum as $y) $affixes[] = $x . $y;

$oldParts = []; $oldWords = [];
do {
    [$parts, $words] = parts(array_merge(array_keys($known), array_keys($found)));
    $new = 0; $row = []; $tried = 0;
    foreach ($parts as $a) {
        $aOld = isset($oldParts[$a]);
        if (!$aOld && strlen($a) > 5) $row[] = $a;
        foreach ($parts as $b) {
            if ($aOld && isset($oldParts[$b])) continue;
            $l = strlen($a) + strlen($b);
            if ($l > 5 && $l <= 40) $row[] = $a . $b;
        }
        if (count($row) > 4096) { $tried += count($row); $new += try_names($row); $row = []; }
    }
    foreach ($parts as $a) {
        if (isset($oldParts[$a])) continue;
        foreach ($affixes as $x) {
            $l = strlen($a) + strlen($x);
            if ($l > 5 && $l <= 40) { $row[] = $a . $x; $row[] = $x . $a; }
        }
        if (count($row) > 4096) { $tried += count($row); $new += try_names($row); $row = []; }
    }
    foreach ($words as $a) foreach ($words as $b) {
        $abOld = isset($oldWords[$a]) && isset($oldWords[$b]);
        foreach ($words as $c) {
            if ($abOld && isset($oldWords[$c])) continue;
            $row[] = $a . $b . $c;
            $row[] = strtolower($a . $b . $c);
        }
        if (count($row) > 4096) { $tried += count($row); $new += try_names($row); $row = []; }
    }
    $tried += count($row);
    $new += try_names($row);
    $oldParts = array_flip($parts); $oldWords = array_flip($words);
    echo "built ", count($parts), " parts, ", count($words), " words, $tried tried, $new new\n";
} while ($new > 0);

ksort($found, SORT_STRING);
foreach ($found as $n => $per) foreach ($per as $d => $r) echo "name $d $n ", bin2hex($r), "\n";
echo "end\n";
