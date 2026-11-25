<?php
echo "before\n";
interface I
{
    static function m();
}
echo I::m(), "\n";
echo "after\n";
