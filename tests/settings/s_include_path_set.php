<?php
echo get_include_path(), "\n";
var_dump(ini_set('include_path', 'inc'));
include 'beside.php';
var_dump(ini_get('include_path'));
