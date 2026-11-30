<?php
echo "before\n";
class A
{
    protected function m() {}
}
class B extends A
{
    private function m() {} // refused here
}
echo "after\n";
