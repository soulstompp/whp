<?php
var_export(PHP_INT_MIN); echo "\n";
var_export([PHP_INT_MIN]); echo "\n";
var_export([PHP_INT_MIN => 1]); echo "\n";
var_export(-9223372036854775807 - 1); echo "\n";
var_export(-PHP_INT_MAX); echo "\n";
var_export(PHP_INT_MIN + 1); echo "\n";
var_export(-9223372036854775808); echo "\n";
$s = var_export(PHP_INT_MIN, true); echo strlen($s), " ", $s, "\n";
var_export([[PHP_INT_MIN]]); echo "\n";
var_dump(PHP_INT_MIN);
print_r(PHP_INT_MIN); echo "\n";
print_r([PHP_INT_MIN => PHP_INT_MIN]); echo "\n";
echo PHP_INT_MIN, "\n";
var_dump([PHP_INT_MIN => PHP_INT_MIN]);
