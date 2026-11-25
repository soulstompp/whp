<?php
echo "before\n";
trait T { function hi() { return 1; } }
class C
{
    use T { T::hi as there; }
}
echo (new C)->there(), "\n";
echo "after\n";
