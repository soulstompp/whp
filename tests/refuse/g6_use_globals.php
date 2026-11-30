<?php
echo "x\n";
function test()
{
    $fn = function (
        $a
    ) use (
        $GLOBALS
    ) {
        var_dump($a);
    };
}
