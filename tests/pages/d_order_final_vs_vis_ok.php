<?php
echo "before\n";
class A
{
    final public function m() {}
}
class B extends A
{
    private function n($a) {}
}
echo "after\n";
