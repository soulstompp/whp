<?php
echo "before\n";
enum E // refused here
{
    case A;
    static function cases(): array { return []; }
}
echo "after\n";
