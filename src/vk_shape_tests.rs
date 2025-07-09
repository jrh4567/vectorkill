mod tests {
    use macroquad::prelude::*;
    use crate::vk_shape::Shape;
    const CENTER: Vec2 = Vec2::new(0.0, 0.0);

    #[test]
    fn test_new() {
        let node = Shape::new(CENTER, 4, 25., 0.);
        assert_eq!(node.rotation, 0.);
    }

    #[test]
    fn test_circle_collision() {
        // Circle vs Circle (overlapping)
        let circle1 = Shape::new(CENTER, 0, 10.0, 0.0);
        let circle2 = Shape::new(Vec2::new(15.0, 0.0), 0, 10.0, 0.0);
        assert!(circle1.is_colliding(&circle2), "Two circles should collide");

        // Circle vs Circle (not overlapping)
        let circle3 = Shape::new(Vec2::new(30.0, 0.0), 0, 10.0, 0.0);
        assert!(!circle1.is_colliding(&circle3), "Two circles should not collide");
    }

    #[test]
    fn test_circle_polygon_collision() {
        // Create a square (4 sides) centered at (0,0) with radius 20
        let square = Shape::new(Vec2::new(0.0, 0.0), 4, 20.0, 0.0);

        // Circle inside the square
        let circle_inside = Shape::new(Vec2::new(0.0, 0.0), 0, 10.0, 0.0);
        assert!(circle_inside.is_colliding(&square), "Circle inside square should collide");

        // Circle near the edge
        let circle_near = Shape::new(Vec2::new(25.0, 0.0), 0, 10.0, 0.0);
        assert!(circle_near.is_colliding(&square), "Circle near edge should collide");

        // Circle far away
        let circle_far = Shape::new(Vec2::new(50.0, 0.0), 0, 10.0, 0.0);
        assert!(!circle_far.is_colliding(&square), "Circle far away should not collide");
    }

    #[test]
    fn test_polygon_collision() {
        // Create two overlapping squares
        let square1 = Shape::new(Vec2::new(0.0, 0.0), 4, 20.0, 0.0);
        let square2 = Shape::new(Vec2::new(10.0, 0.0), 4, 20.0, 0.0);
        assert!(square1.is_colliding(&square2), "Two overlapping squares should collide");

        // Create two non-overlapping squares
        let square3 = Shape::new(Vec2::new(50.0, 0.0), 4, 20.0, 0.0);
        assert!(!square1.is_colliding(&square3), "Two non-overlapping squares should not collide");
    }
}
