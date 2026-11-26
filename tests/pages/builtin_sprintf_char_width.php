<?php
// sprintf: %c writes one byte and keeps its width and padding.
foreach (['%c', '%5c', '%-5c', '%05c', "%'x5c", '%-05c', '%1c', '%.3c'] as $f) {
    foreach ([65, 321, -191, "66", 97.9, true] as $v) {
        echo $f, ' ', var_export($v, true), ' [', bin2hex_like(sprintf($f, $v)), "]\n";
    }
}

function bin2hex_like($s) {
    $out = '';
    for ($i = 0; $i < strlen($s); $i++) {
        $c = ord($s[$i]);
        $out .= ($c >= 32 && $c < 127) ? $s[$i] : '\\' . $c;
    }
    return $out;
}
