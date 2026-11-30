<?php
set_error_handler(function ($n, $s) { echo "handled $n: $s\n"; return true; }, E_USER_ERROR);
function g($n) { trigger_error("taken $n", E_USER_ERROR); echo "goes on\n"; }
g(1);
$l = error_get_last();
echo implode(",", array_keys($l)), " ", $l['type'], " ", $l['message'], "\n";
echo @$undefined;
g(2);
echo implode(",", array_keys(error_get_last())), "\n";
error_clear_last();
var_dump(error_get_last());
@trigger_error("silenced but fatal", E_USER_ERROR);
