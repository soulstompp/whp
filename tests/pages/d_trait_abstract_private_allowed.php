<?php
echo "before\n";
trait T
{
    abstract private function m();
    function call() { return $this->m(); }
}
class C
{
    use T;
    private function m() { return "m"; }
}
echo (new C)->call(), "\n";
echo "after\n";
