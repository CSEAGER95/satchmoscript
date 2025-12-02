// Class definition and instantiation
class Person {
    init(name, age) {
        this.name = name;
        this.age = age;
    }
    
    greet() {
        print "Hello, my name is " + this.name;
    }
}

var person = Person("Alice", 25);
person.greet();
print person.name;
