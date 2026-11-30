<?php
try {
    var_dump(hash_equals('foo', 'foo'));
    var_dump(hash_equals('foo', null));
} catch (\Throwable $e) {
    $args = $e->getTrace()[0]['args'];
}
var_dump($args);
var_dump($args[0] == $args[1]); // refused here
