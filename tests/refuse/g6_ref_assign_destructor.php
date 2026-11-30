<?php
class Test
{
    function __destruct()
    {
        $GLOBALS['a'] = null;
    }
}
$a = new Test;
$tmp = 1;
$a = &$tmp;
var_dump($a);
unset($a, $tmp);
$a = new Test;
$tmp = new Test;
var_dump($a = &$tmp); // refused here
