<?php
echo "before\n";
class A
{
    final public function m() {}
}
class B extends A
{
    private function m($a) {}
}
echo "after\n";
