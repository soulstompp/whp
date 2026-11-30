<?php
function main_fn() {}
echo "main: $shared\n";
$from_main = "from the page";
$held_main = new Held("the page's");
var_dump(include_once __DIR__ . '/inc/pre.php');
var_dump(ini_get('auto_prepend_file'), ini_set('auto_prepend_file', ''));
echo "main ends\n";
