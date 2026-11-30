<?php
try {
    password_hash("foo");
} catch (\Throwable $e) {
    echo $e, PHP_EOL;
    $s = $e->getTrace()[0]['args'][0];
}
var_dump($s->getValue()); // refused here
