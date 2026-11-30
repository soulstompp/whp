<?php
class X implements JsonSerializable {
    public $prop = "value";
    public function jsonSerialize(): mixed {
        global $arr;
        unset($arr[0]);
        return $this;
    }
}
$arr = [new X()];
var_dump(json_encode([&$arr])); // refused here
