<?php
echo "before\n";
trait T {}
class C
{
    use T;
}
echo "after\n";
