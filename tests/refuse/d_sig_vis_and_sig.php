<?php
echo "before\n";
class A
{
    public function m($a) {}
}
class B extends A
{
    protected function m($a, $b) {} // refused here
}
echo "after\n";
