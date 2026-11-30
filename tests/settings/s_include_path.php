<?php
echo get_include_path(), "\n";
include 'x.php';
include 'y.php';
include 'beside.php';
var_dump(set_include_path('inc/ipb'), get_include_path());
include 'x.php';
ini_restore('include_path');
echo get_include_path(), "\n";
var_dump(set_include_path(''));
