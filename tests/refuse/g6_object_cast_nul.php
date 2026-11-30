<?php
$plain = (object) ["a" => 1, "b" => 2];
var_dump($plain);
$obj = (object) ["\0A\0b" => 42, "\0*\0c" => 24]; // refused here
foreach ($obj as $k => $v) {
    var_dump($k, $v);
}
