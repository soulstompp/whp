<?php
echo "before\n";
trait T
{
    private function hi() { return "hi"; }
    public function lo() { return "lo"; }
}
class C
{
    use T { hi as public; lo as protected lo2; }
    function call() { return $this->lo2(); }
}
$c = new C;
echo $c->hi(), $c->lo(), $c->call(), "\n";
echo "after\n";
