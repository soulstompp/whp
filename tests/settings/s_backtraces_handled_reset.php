<?php
set_error_handler(function ($n, $s) { echo "handled $n: $s\n"; return true; }, E_USER_ERROR);
function g($n) { trigger_error("taken $n", E_USER_ERROR); echo "goes on\n"; }
g(1);
echo @$undefined;
$l = error_get_last();
echo implode(",", array_keys($l)), " ", $l['message'], "\n";
g(2);
error_reporting(E_ALL & ~E_WARNING);
echo $hidden;
error_reporting(E_ALL);
echo implode(",", array_keys(error_get_last())), " ", error_get_last()['message'], "\n";
g(3);
echo $shown;
echo implode(",", array_keys(error_get_last())), " ", error_get_last()['message'], "\n";
restore_error_handler();
@trigger_error("silenced but fatal", E_USER_ERROR);
