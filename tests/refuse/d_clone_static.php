<?php
echo "before\n";
class C
{
    static function __clone() {} // refused here
}
echo "after\n";
