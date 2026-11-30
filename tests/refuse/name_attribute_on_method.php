<?php
echo "a\n";
class P
{
    public function f() { return 1; }
}
class C extends P
{
    #[\Override] // refused here
    public function f() { return 2; }
}
echo (new C)->f(), "\n";
