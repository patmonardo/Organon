# From Node to Model — The Recovery of Form

**Why does a Model looking for the first field admit `[position=2]`?**

In [Doctrine’s Node table](/schemas/BaseFrame/node/properties?view=data),
find `/schemas/Field/position`. The DataFrame gives the column `position`
its type, `i64`. The Node holds a particular value in that column, **2**.
The field that orders the fields is itself third.

The [Field declaration](/schemas/Field) names its type `Int`.
Now open [Field in Directory](http://127.0.0.1:3387/schemas/Field).
This second Dataset also stores a Model. Its Form makes a requirement
explicit enough to test against a proposed value.

| FeatStruct | Model Form · Is it a number? | Feature · Is it first? |
| --- | --- | --- |
| [`[position=0]`](http://127.0.0.1:3387/schemas/Field?mark=%5Bposition%3D0%5D) | Admitted | Yes |
| [`[position=2]`](http://127.0.0.1:3387/schemas/Field?mark=%5Bposition%3D2%5D) | Admitted | No |
| [`[position=bad]`](http://127.0.0.1:3387/schemas/Field?mark=%5Bposition%3Dbad%5D) | Refused | — |

Each link runs the **Form check**. The last column follows from the
Feature’s rule, `is_first_field`, which tests whether `position = 0`.

That is how **2** can be a perfectly good position and still fail to be first.
