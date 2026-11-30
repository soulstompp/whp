<?php
echo "before\n";
$n = 1;
$f = function () use ($n) {
    static $m;
    static $n;
};
