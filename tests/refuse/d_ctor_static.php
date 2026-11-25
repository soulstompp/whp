<?php
echo "before\n";
class C
{
    static function __construct() {} // refused here
}
echo "after\n";
