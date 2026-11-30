<?php
echo "before\n";
enum E
{
    case A;
    public static function x() { return 1; }
}
echo E::x(), "\n";
echo "after\n";
