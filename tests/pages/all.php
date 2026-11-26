<?php
// Every superglobal on the command line, each dumped whole, then $GLOBALS's keys at the top and in a function.
// The request's time differs from run to run: each of its two keys holds a check of it instead.
$t = $_SERVER['REQUEST_TIME'];
$f = $_SERVER['REQUEST_TIME_FLOAT'];
$_SERVER['REQUEST_TIME_FLOAT'] = is_float($f) && $t === (int) $f;
$_SERVER['REQUEST_TIME'] = is_int($t) && $f - $t < 1;
unset($t, $f);
echo "== argv\n"; var_dump($argv);
echo "== argc\n"; var_dump($argc);
echo "== _SERVER\n"; var_dump($_SERVER);
echo "== _ENV\n"; var_dump($_ENV);
echo "== _GET\n"; var_dump($_GET);
echo "== _POST\n"; var_dump($_POST);
echo "== _COOKIE\n"; var_dump($_COOKIE);
echo "== _FILES\n"; var_dump($_FILES);
echo "== _REQUEST\n"; var_dump($_REQUEST);
echo "== GLOBALS top\n"; var_dump(array_keys($GLOBALS));
function f() {
    echo "== GLOBALS fn\n"; var_dump(array_keys($GLOBALS));
    var_dump(isset($argv), isset($GLOBALS['argv']), $GLOBALS['argc']);
}
f();
$late = 1;
echo "== GLOBALS after \$late\n"; var_dump(array_keys($GLOBALS));
