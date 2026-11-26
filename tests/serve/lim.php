<?php
// The request superglobals in brief, for the limits: counts, keys, nesting depth, files' sizes and errors
// (the oracle's lim.php without php://input, which whp does not read yet, and without an arrow function).
function depth($v) { if (!is_array($v)) return 0; $d = 0; foreach ($v as $x) $d = max($d, depth($x)); return $d + 1; }
function sizes($files) { $s = []; foreach ($files as $k => $f) $s[$k] = [$f['size'], $f['error']]; return $s; }
foreach (['GET' => $_GET, 'POST' => $_POST, 'COOKIE' => $_COOKIE, 'REQUEST' => $_REQUEST] as $n => $a) {
    $k = array_keys($a);
    echo "$n count=", count($a), ' depth=', depth($a) - 1, ' keys=', count($k) > 8 ? implode(',', array_slice($k, 0, 3)) . ',...,' . implode(',', array_slice($k, -3)) : implode(',', $k), "\n";
}
$fk = array_keys($_FILES);
echo 'FILES count=', count($_FILES), ' keys=', count($fk) > 8 ? implode(',', array_slice($fk, 0, 3)) . ',...,' . implode(',', array_slice($fk, -3)) : implode(',', $fk), ' ', json_encode(sizes(count($_FILES) > 4 ? array_slice($_FILES, -2) : $_FILES)), "\n";
echo 'CONTENT_LENGTH=', $_SERVER['CONTENT_LENGTH'] ?? '(unset)', "\n";
