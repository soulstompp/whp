<?php
function g()
{
    static $m = [1];
    return $m;
}
$y = g(...);
echo "made\n";
var_dump($y); // refused here
