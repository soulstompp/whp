<?php
$o = new stdClass;
try {
    var_dump(hash_equals('foo', 'foo'));
    var_dump(hash_equals('foo', null));
} catch (\Throwable $e) {
    echo $e, PHP_EOL;
    $a = $e->getTrace()[0]['args'];
}
try {
    var_dump(hash_hmac('foo', 'bar', 'baz'));
} catch (\Throwable $e) {
    echo $e, PHP_EOL;
}
foreach ([fn() => password_hash("foo"), fn() => password_hash("foo", "Invalid")] as $f) {
    try {
        $f();
    } catch (\Throwable $e) {
        echo $e->getTraceAsString(), PHP_EOL;
    }
}
var_dump($a);
$s = $a[0];
try {
    $s->x = 1;
} catch (Error $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
var_dump(isset($s->value), $s instanceof SensitiveParameterValue, (array) $s, get_object_vars($s));
var_export($s);
echo "\n";
print_r($s);
echo "\n", get_class($s), " ", json_encode($a), "\n";
$c = clone $s;
var_dump($c, $s == $s);
unset($a, $s, $c, $e);
var_dump(new stdClass);
