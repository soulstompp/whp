<?php
echo "before\n";
class C
{
    use T;
}
trait T { function hi() { return "hi"; } }
echo (new C)->hi(), "\n";
echo "after\n";
