<?php
echo "the page goes out whole\n";
var_dump(ini_get('output_buffering'), ini_get('implicit_flush'), ini_set('output_buffering', '0'), ini_set('implicit_flush', '1'));
include "inc/uncaught.php";
