<?php
echo "before\n";
trait T {}
class C extends T // refused here
{
}
echo "after\n";
