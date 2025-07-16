mod tests {
    use std::collections::HashSet;
    use crate::vk_shape::point_in_polygon;

    use macroquad::prelude::*;
    use crate::{player::Player, vk_shape::Shape};
    const CENTER: Vec2 = Vec2::new(0.0, 0.0);

    #[test]
    fn test_new() {
        let node = Shape::new(CENTER, 4, 25., 0.);
        assert_eq!(node.rotation, 0.);
    }


    #[test]
    fn test_point_inside_square() {
        let square = vec![
            Vec2 { x: 0.0, y: 0.0 },
            Vec2 { x: 0.0, y: 1.0 },
            Vec2 { x: 1.0, y: 1.0 },
            Vec2 { x: 1.0, y: 0.0 },
        ];
        let point = Vec2 { x: 0.5, y: 0.5 };
        assert!(point_in_polygon(point, &square));
    }

    #[test]
    fn test_point_outside_square() {
        let square = vec![
            Vec2 { x: 0.0, y: 0.0 },
            Vec2 { x: 0.0, y: 1.0 },
            Vec2 { x: 1.0, y: 1.0 },
            Vec2 { x: 1.0, y: 0.0 },
        ];
        let point = Vec2 { x: 1.5, y: 0.5 };
        assert!(!point_in_polygon(point, &square));
    }

    #[test]
    fn test_point_on_edge() {
        let square = vec![
            Vec2 { x: 0.0, y: 0.0 },
            Vec2 { x: 0.0, y: 1.0 },
            Vec2 { x: 1.0, y: 1.0 },
            Vec2 { x: 1.0, y: 0.0 },
        ];
        let point = Vec2 { x: 0.0, y: 0.5 };
        assert!(point_in_polygon(point, &square)); // Depending on definition, edge may be considered inside
    }

    #[test]
    fn test_point_on_vertex() {
        let triangle = vec![
            Vec2 { x: 0.0, y: 0.0 },
            Vec2 { x: 1.0, y: 0.0 },
            Vec2 { x: 0.5, y: 1.0 },
        ];
        let point = Vec2 { x: 0.0, y: 0.0 };
        assert!(point_in_polygon(point, &triangle)); // May vary depending on policy
    }

    #[test]
    fn test_point_inside_concave_polygon() {
        let concave = vec![
            Vec2 { x: 0.0, y: 0.0 },
            Vec2 { x: 2.0, y: 0.0 },
            Vec2 { x: 2.0, y: 2.0 },
            Vec2 { x: 1.0, y: 1.0 },
            Vec2 { x: 0.0, y: 2.0 },
        ];
        let point = Vec2 { x: 1.0, y: 1.5 };
        assert!(!point_in_polygon(point, &concave));
    }

    #[test]
    fn test_empty_polygon() {
        let polygon: Vec<Vec2> = vec![];
        let point = Vec2 { x: 0.0, y: 0.0 };
        assert!(!point_in_polygon(point, &polygon));
    }

    #[test]
    fn test_degenerate_polygon_single_point() {
        let polygon = vec![Vec2 { x: 1.0, y: 1.0 }];
        let point = Vec2 { x: 1.0, y: 1.0 };
        assert!(!point_in_polygon(point, &polygon));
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
        let square = Shape::new(Vec2::new(0.0, 0.0), 4, 20.0, 45.0);

        // Circle inside the square
        let circle_inside = Shape::new(Vec2::new(0.0, 0.0), 0, 10.0, 0.0);
        assert!(circle_inside.is_colliding(&square), "Circle inside square should collide");

        // Circle near the edge
        let circle_near = Shape::new(Vec2::new(20.0, 0.0), 0, 10.0, 0.0);
        assert!(circle_near.is_colliding(&square), "Circle 1 near edge should collide");

        let circle_near_2 = Shape::new(Vec2::new(21.0, 0.0), 0, 10.0, 0.0);
        assert!(circle_near_2.is_colliding(&square), "Circle 2 near edge should collide");

        let circle_near_3 = Shape::new(Vec2::new(19.0, 0.0), 0, 10.0, 0.0);
        assert!(circle_near_3.is_colliding(&square), "Circle 3 near edge should collide");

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

    #[test]
    fn test_player_square_collision() {
        // generate a grid of squares
        let mut sqs: Vec<Shape> = Vec::new();
        let n = 7;
        let sq_size = 10;
        let pad = 5;
        for i in 0..n {
            for j in 0..n {
                sqs.push(Shape::new(Vec2::new((i * (sq_size + pad)) as f32, (j * (sq_size + pad)) as f32), 4, (sq_size as f32), 45.));
            }
        }

        let player = Player::new(Vec2::new(((n-1) * (sq_size + pad)) as f32 / 2., ((n-1) * (sq_size + pad)) as f32 / 2.), 100, 0.);

        let intersections: HashSet<usize> = HashSet::from([9, 16, 23, 30, 17, 24, 31, 38, 11, 18, 25]);

        for (i,s) in sqs.iter().enumerate() {
            if intersections.contains(&i) {
                assert!(s.is_colliding(&player.shape), "Box {} isn't colliding and should be", i)
            } else {
                assert!(!s.is_colliding(&player.shape), "Box {} is colliding and shouldn't be", i)
            }
        }

        // player.draw();
        // for (i,s) in sqs.iter().enumerate() {
        //     if intersections.contains(&i) {
        //         if s.is_colliding(&player.shape) {
        //             s.draw_lines(GREEN);
        //         } else {
        //             s.draw_lines(ORANGE);
        //         }
        //     } else {
        //         if !s.is_colliding(&player.shape) {
        //             s.draw_lines(RED);
        //         } else {
        //             s.draw_lines(ORANGE);
        //         }
        //     }
        //     draw_text(format!("{}",i).as_str(), s.center.x - (sq_size as f32 / 2.), s.center.y, 8., RED);
        // }
    }

    #[test]
    fn test_mtv_functionality() {
        // Test circle-circle MTV
        let circle1 = Shape::new(Vec2::new(0.0, 0.0), 0, 10.0, 0.0);
        let circle2 = Shape::new(Vec2::new(15.0, 0.0), 0, 10.0, 0.0);
        
        if let Some(mtv) = circle1.is_colliding_mtv(&circle2) {
            // MTV should point from circle1 to circle2
            assert!(mtv.x > 0.0, "MTV should point in positive X direction");
            assert!(mtv.length() > 0.0, "MTV should have non-zero length");
            // Overlap should be 20 - 15 = 5
            assert!((mtv.length() - 5.0).abs() < 0.01, "MTV length should be approximately 5");
        } else {
            panic!("Circles should be colliding");
        }

        // Test non-colliding circles
        let circle3 = Shape::new(Vec2::new(30.0, 0.0), 0, 10.0, 0.0);
        assert!(circle1.is_colliding_mtv(&circle3).is_none(), "Non-colliding circles should return None");

        // Test polygon-polygon MTV
        let square1 = Shape::new(Vec2::new(0.0, 0.0), 4, 20.0, 0.0);
        let square2 = Shape::new(Vec2::new(10.0, 0.0), 4, 20.0, 0.0);
        
        if let Some(mtv) = square1.is_colliding_mtv(&square2) {
            assert!(mtv.length() > 0.0, "MTV should have non-zero length for overlapping squares");
        } else {
            panic!("Overlapping squares should be colliding");
        }

        // Test non-colliding polygons
        let square3 = Shape::new(Vec2::new(50.0, 0.0), 4, 20.0, 0.0);
        assert!(square1.is_colliding_mtv(&square3).is_none(), "Non-colliding squares should return None");
    }

    #[test]
    fn test_mtv_comprehensive() {
        // Test circle-polygon MTV
        let circle = Shape::new(Vec2::new(0.0, 0.0), 0, 5.0, 0.0);
        let square = Shape::new(Vec2::new(8.0, 0.0), 4, 10.0, 0.0);
        
        if let Some(mtv) = circle.is_colliding_mtv(&square) {
            assert!(mtv.length() > 0.0, "Circle-polygon MTV should have non-zero length");
        } else {
            panic!("Circle and square should be colliding");
        }

        // Test MTV direction consistency
        let circle1 = Shape::new(Vec2::new(0.0, 0.0), 0, 10.0, 0.0);
        let circle2 = Shape::new(Vec2::new(5.0, 0.0), 0, 10.0, 0.0);
        
        if let Some(mtv12) = circle1.is_colliding_mtv(&circle2) {
            if let Some(mtv21) = circle2.is_colliding_mtv(&circle1) {
                // MTV should be opposite for symmetric collision
                let dot_product = mtv12.dot(mtv21);
                assert!(dot_product < 0.0, "MTV vectors should point in opposite directions");
                assert!((mtv12.length() - mtv21.length()).abs() < 0.01, "MTV magnitudes should be equal");
            } else {
                panic!("Circle2 to Circle1 should also be colliding");
            }
        } else {
            panic!("Circle1 to Circle2 should be colliding");
        }

        // Test edge case: same position circles
        let circle_same1 = Shape::new(Vec2::new(0.0, 0.0), 0, 10.0, 0.0);
        let circle_same2 = Shape::new(Vec2::new(0.0, 0.0), 0, 10.0, 0.0);
        
        if let Some(mtv) = circle_same1.is_colliding_mtv(&circle_same2) {
            assert!(mtv.length() > 0.0, "Same position circles should have non-zero MTV");
        } else {
            panic!("Same position circles should be colliding");
        }
    }
}
