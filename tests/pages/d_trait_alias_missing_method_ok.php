<?php
echo "before\n";
trait T { function hi() { return 1; } }
class C
{
    use T { hi as there; }
}
echo (new C)->there(), "\n";
echo "after\n";
