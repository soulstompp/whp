<?php
function f($s, $n, $x, $a) { throw new RuntimeException("boom"); }
try { f("a long string argument", 42, 1/3, [1]); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; var_dump(array_key_exists('args', $e->getTrace()[0])); $kept = $e; }
try { intdiv(1, 0); } catch (Error $e) { echo $e->getTraceAsString(), "\n"; }
foreach (["abcdefghij", 2.5, 7, null, [1]] as $v) {
    try { echo match($v) { 99 => 1 }; } catch (\UnhandledMatchError $e) { echo $e->getMessage(), "\n"; }
}
var_dump(ini_set('zend.exception_string_param_max_len', '5'), ini_set('zend.exception_string_param_max_len', '1000001'));
echo $kept->getTraceAsString(), "\n";
f("short", 1, 2.0, []);
