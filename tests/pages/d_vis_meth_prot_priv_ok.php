<?php
echo "before\n";
class A
{
    protected function m() {}
}
class B extends A
{
    public function m() {}
}
echo "after\n";
