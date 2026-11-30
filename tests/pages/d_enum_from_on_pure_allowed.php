<?php
echo "before\n";
enum E
{
    case A;
    static function from($v) { return self::A; }
}
echo E::from(1)->name, "\n";
echo "after\n";
