<?php
// error_get_last() records every message, silenced by @, by error_reporting(0) or by
// display_errors=0; error_clear_last() clears it.
$e_l = error_get_last(); if ($e_l) { echo $e_l['file'], "\n"; unset($e_l['file']); } var_dump($e_l);
$x = $u;
$e_l = error_get_last(); if ($e_l) { echo $e_l['file'], "\n"; unset($e_l['file']); } var_dump($e_l);
$a = []; $y = $a['k'];
$l = error_get_last();
var_dump($l['type'], $l['message'], $l['file'] === __FILE__, $l['line'], array_keys($l));
error_clear_last();
$e_l = error_get_last(); if ($e_l) { echo $e_l['file'], "\n"; unset($e_l['file']); } var_dump($e_l);
$x = @$u2;
$e_l = error_get_last(); if ($e_l) { echo $e_l['file'], "\n"; unset($e_l['file']); } var_dump($e_l);
error_reporting(0);
$x = $u3;
$e_l = error_get_last(); if ($e_l) { echo $e_l['file'], "\n"; unset($e_l['file']); } var_dump($e_l);
error_reporting(E_ALL);
ini_set('display_errors', '0');
$x = $u4;
$e_l = error_get_last(); if ($e_l) { echo $e_l['file'], "\n"; unset($e_l['file']); } var_dump($e_l);
ini_set('display_errors', '1');
trigger_error("mine", E_USER_WARNING);
$e_l = error_get_last(); if ($e_l) { echo $e_l['file'], "\n"; unset($e_l['file']); } var_dump($e_l);
var_dump(error_clear_last());
function in_fn() { return $fn_u; }
in_fn();
$e_l = error_get_last(); if ($e_l) { echo $e_l['file'], "\n"; unset($e_l['file']); } var_dump($e_l);
include 'inc/w_inc.php';
$e_l = error_get_last(); if ($e_l) { echo $e_l['file'], "\n"; unset($e_l['file']); } var_dump($e_l);
try { error_get_last(1); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { error_clear_last(1); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "end\n";
