<?php
namespace A;
const K = 1;
const K = 2;
echo K, "\n";
var_dump(define('A\K', 3));
var_dump(define('a\K', 4));
var_dump(\define('\A\K', 5));
echo K, "\n";
namespace a\b;
const K = 1;
const K = 2;
var_dump(@\define('A\B\K', 3));
echo \error_get_last()['message'], "\n";
echo "end\n";
