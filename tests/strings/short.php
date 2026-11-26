<?php
// The entity names of up to five letters and digits each doctype decodes, read off PHP itself:
// every one tried. built.php finds the longer ones. inner-warren's docs/plans/whp/strings.nu
// writes them beside data.php's tables.
// Every string is written as hex.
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

$alnum = str_split('abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789');
// Each name `$prefix` starts, of `$more` letters and digits more, a row of 62 at a time.
function walk(string $prefix, int $more): void {
    global $alnum;
    $row = [];
    foreach ($alnum as $c) $row[] = $prefix . $c;
    try_names($row);
    if ($more > 1) foreach ($row as $p) walk($p, $more - 1);
}
walk('', 5);
ksort($found, SORT_STRING);
foreach ($found as $n => $per) foreach ($per as $d => $r) echo "name $d $n ", bin2hex($r), "\n";
echo "end\n";
