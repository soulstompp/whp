<?php
echo "before\n";
class C
{
    public static function __get($n) { return 1; } // refused here
}
echo "after\n";
