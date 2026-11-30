<?php
echo "before\n";
trait T1 { function hi() { return 1; } }
trait T2 { function hi() { return 2; } }
class C
{
    use T1, T2 { T2::hi insteadof T1; }
}
echo (new C)->hi(), "\n";
echo "after\n";
