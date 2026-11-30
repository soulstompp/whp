<?php
// What PHP took from its files and flags: the file it loaded, the files it scanned, every
// setting's value, and what get_cfg_var gives for each name of names.txt. A byte outside
// printable ASCII is written \xHH, a backslash \\, and no value \N.
function esc($s) {
    $o = '';
    for ($i = 0; $i < strlen($s); $i++) {
        $b = ord($s[$i]);
        if ($s[$i] === '\\') {
            $o .= '\\\\';
        } elseif ($b < 0x20 || $b > 0x7e) {
            $o .= sprintf('\\x%02x', $b);
        } else {
            $o .= $s[$i];
        }
    }
    return $o;
}
$f = php_ini_loaded_file();
echo "loaded\t", $f === false ? '\N' : esc($f), "\n";
$scanned = php_ini_scanned_files();
if ($scanned !== false) {
    foreach (explode(",\n", rtrim($scanned, "\n")) as $s) {
        echo "scanned\t", esc($s), "\n";
    }
}
foreach (ini_get_all(null, false) as $k => $v) {
    echo "ini\t", esc($k), "\t", $v === null ? '\N' : esc($v), "\n";
}
foreach (file('/w/names.txt', FILE_IGNORE_NEW_LINES) as $n) {
    $v = get_cfg_var($n);
    if (is_string($v)) {
        echo "cfg\t", esc($n), "\t", esc($v), "\n";
    } elseif (is_array($v)) {
        foreach ($v as $k => $x) {
            echo "item\t", esc($n), "\t", is_int($k) ? "i$k" : 's' . esc($k), "\t", esc($x), "\n";
        }
    }
}
echo "end\n";
