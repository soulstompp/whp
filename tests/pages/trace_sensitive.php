<?php
// An argument PHP marks sensitive shows in a trace as a SensitiveParameterValue, which shows
// nothing of it.
try { hash_equals("a", 1); } catch (TypeError $e) {
    echo $e->getTraceAsString(), "\n";
    var_dump($e->getTrace()[0]['args']);
    print_r($e->getTrace()[0]['args']);
}
try { password_hash("pw", "nope"); } catch (Throwable $e) {
    echo $e->getTraceAsString(), "\n";
    $v = $e->getTrace()[0]['args'][0];
    var_dump($v, (array)$v, get_object_vars($v), json_encode($v), $v instanceof SensitiveParameterValue, get_class($v));
    var_export($v);
    echo "\n";
    try { $v->x = 1; } catch (Error $e) { echo $e->getMessage(), "\n"; }
    $w = clone $v;
    var_dump($w);
}
try { hash_hmac('nope', 'data', 'key'); } catch (ValueError $e) { echo $e->getTraceAsString(), "\n"; }
function f($a) { return hash_equals($a, []); }
try { f('x'); } catch (TypeError $e) { echo $e->getTraceAsString(), "\n"; }
