<?php
echo "before\n";
class C implements UnitEnum // refused here
{
    public static function cases(): array { return []; }
}
echo "after\n";
