<?php
echo "before\n";
interface I
{
    static function m();
}
echo I::m(), "\n"; // refused here
echo "after\n";
