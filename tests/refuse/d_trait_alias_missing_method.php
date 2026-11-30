<?php
echo "before\n";
trait T { function hi() { return 1; } }
class C // refused here
{
    use T { nope as there; }
}
echo "after\n";
