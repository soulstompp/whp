<?php
echo "a\n";
class S implements Serializable // refused here
{
    public function serialize() { return "x"; }
    public function unserialize($data) {}
    public function __serialize(): array { return []; }
    public function __unserialize(array $data): void {}
}
echo "b\n";
