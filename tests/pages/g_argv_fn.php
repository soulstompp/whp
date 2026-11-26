<?php
// $argv and $argc are plain globals, not superglobals: inside a function they are locals.
function f() { var_dump(isset($argv)); global $argc; var_dump($argc); }
f();
var_dump($_SERVER['argc'], $_SERVER['argv']);
