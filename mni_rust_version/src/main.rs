use std::{f64::consts::PI, time::SystemTime};

use math_vector::Vector; // Used to store and manipulate vectors
use rand::SeedableRng;   // Used for RNG

// Represents whether a solar object is the sun or not
#[derive(PartialEq, Clone, Debug)]
enum ObjectType {RigidBody, Sun}

// Time step, in seconds. Currently 15 minutes, seems good.
const DT: f64 = 15. * 60.;

// Constants. G is Newton's gravitational constant, the others are to make laying out positions etc later more readable
const G: f64 = 6.67e-11;
const KM: f64 = 1000.;
const AU: f64 = 150000000. * KM;

// Represents a single solar object, with all defining information included in the object
#[derive(Clone)]
struct SolarObject {
    object_type: ObjectType,
    position: Vector<f64>,
    momentum: Vector<f64>,
    radius: f64,
    density: f64,
    net_force: Vector<f64>,
    is_deleted: bool,
    index: usize,
    is_earth: bool
}

impl SolarObject {
    // Returns the mass of the object. Masses are not directly stored so that the Roche limit calculation is easier
    pub fn mass(&self) -> f64 {
        self.density * 4./3. * PI * self.radius.powi(3)
    }

    // Returns the gravity that the other object exerts on this one
    pub fn gravity_on(&self, other_object: &SolarObject) -> Vector<f64> {
        if self.is_deleted || other_object.is_deleted { return Vector { x: 0., y: 0., z: 0. }; }

        (self.position - other_object.position).normalize() * -G * self.mass() * other_object.mass() / (self.position - other_object.position).length_squared()
    }

    // Returns whether two given objects are close enough that they should merge
    pub fn should_merge_with(&self, other_object: &SolarObject) -> bool {
        // Assume that self is the more massive object
        if self.mass() < other_object.mass() {
            return false;
        }
        // Auto-return false if one of the objects is slated for deletion
        if self.is_deleted || other_object.is_deleted {
            return false;
        }

        let distance: f64 = (self.position - other_object.position).length();

        // The roche constant is greater if one of the objects is the sun
        let roche_constant = if self.object_type == ObjectType::Sun || other_object.object_type == ObjectType::Sun || self.object_type != other_object.object_type { 2.44_f64 } else { 1.44_f64 };

        // From the roche limit formula
        distance < f64::max(self.radius, other_object.radius) * roche_constant * (self.density / other_object.density).cbrt()
    }
}

fn do_single_simulation(_second_system_tilt: f64, _second_system_rotation: f64, planet_phases: &mut Vec<f64>, second_system_offset: Vector<f64>, i_velocity: Vector<f64>, seed: u128) {
    // Master list of solar objects being simulated
    let mut list_of_solar_objects: Vec<SolarObject> = vec![];

    // List of all objects' positions each step. Printed at end for rendering usages
    let mut all_poss: Vec<Vec<Vector<f64>>> = vec![];

    // List of solar objects, constructed as our solar system
    let mut first_solar_system: Vec<SolarObject> = vec![
        SolarObject { // Sun
            object_type: ObjectType::Sun,
            position: Vector { x: 0., y: 0., z: 0., },
            momentum: Vector { x: 0., y: 0., z: 0., },
            radius: 695500000.,
            density: 1408.,
            net_force: Vector { x: 0., y: 0., z: 0. },
            is_deleted: false,
            index: 0,
            is_earth: false,
        },
        SolarObject { // Mercury
            object_type: ObjectType::RigidBody,
            position: Vector { x: 0.387 * AU, y: 0., z: 0., },
            momentum: Vector { x: 0., y: 47400., z: 0., },
            radius: 2440000.,
            density: 5429.,
            net_force: Vector { x: 0., y: 0., z: 0. },
            is_deleted: false,
            index: 0,
            is_earth: false,
        },
        SolarObject { //  Venus
            object_type: ObjectType::RigidBody,
            position: Vector { x: 0.72332 * AU, y: 0., z: 0., },
            momentum: Vector { x: 0., y: -35000., z: 0., },
            radius: 6502000.,
            density: 5243.,
            net_force: Vector { x: 0., y: 0., z: 0. },
            is_deleted: false,
            index: 0,
            is_earth: false,
        },
        SolarObject { // Earth
            object_type: ObjectType::RigidBody,
            position: Vector { x: 1. * AU, y: 0., z: 0., },
            momentum: Vector { x: 0., y: 29830., z: 0., },
            radius: 6390000.,
            density: 5513.,
            net_force: Vector { x: 0., y: 0., z: 0. },
            is_deleted: false,
            index: 0,
            is_earth: false,
        },
        SolarObject { // Mars
            object_type: ObjectType::RigidBody,
            position: Vector { x: 1.524 * AU, y: 0., z: 0., },
            momentum: Vector { x: 0., y: 24100., z: 0., },
            radius: 6390000.,
            density: 3396.,
            net_force: Vector { x: 0., y: 0., z: 0. },
            is_deleted: false,
            index: 0,
            is_earth: false,
        },
    ];

    // Create the object containing the incident solar system
    let mut second_solar_system = first_solar_system.clone();

    // Give the original solar system half the incident's initial momentum, such that system momentum is as close to zero as possible
    first_solar_system.iter_mut().for_each(|obj| {
        obj.momentum -= i_velocity * 0.5;
    });

    // Give section solar system specified config
    second_solar_system.iter_mut().for_each(|obj| {
        let current_planet_rotate = planet_phases.remove(0);

        obj.position.y = obj.position.x * current_planet_rotate.sin();
        obj.position.x *= current_planet_rotate.cos();

        // Rotate each object with the given tilt
        obj.position.z = _second_system_tilt.sin() * obj.position.length();
        obj.position.x *= _second_system_tilt.cos();

        // Rotate the system with the given rotation
        obj.position = obj.position.rotate(_second_system_rotation, Vector { x: 0., y: 0., z: 1. });

        // Apply given offset
        obj.position += second_system_offset;

        // Give initial momentum. The other half goes to the original system to keep total momentum close to zero
        obj.momentum += i_velocity * 0.5;
    });

    // Add solar systems' objects to the main list
    first_solar_system.into_iter().for_each(|obj| {
        list_of_solar_objects.push(obj);
    });
    second_solar_system.into_iter().for_each(|obj| {
        list_of_solar_objects.push(obj);
    });

    let mut temp_counter: usize = 0;
    list_of_solar_objects.iter_mut().for_each(|obj| { // Correct for the speeds being passed in
        obj.momentum *= obj.mass();
        obj.index = temp_counter;
        temp_counter += 1;
        all_poss.push(vec![]);
    });

    let mut current_time: f64 = 0.;

    // Counters for number of collisions and flyaways in this simulation
    let mut num_collisions: usize = 0;
    let mut num_flyaways: usize = 0;

    // Simulate the movement and changes to all objects over one discrete time step
    fn do_single_frame(list_of_solar_objects: &mut Vec<SolarObject>, num_flyaways: &mut usize, num_collisions: &mut usize, _all_poss: &mut [Vec<Vector<f64>>]) {
        // Reset all objects' forces
        list_of_solar_objects.iter_mut().for_each(|obj| {
            obj.net_force = Vector { x: 0., y: 0., z: 0. };
        });
        
        // Loop over all pairs of objects, including differences in order, finding the net force of gravity on each
        for i in 0..list_of_solar_objects.len() {
            for ii in 0..list_of_solar_objects.len() {
                if i == ii { continue; } // Skip if the two selected objects are the same

                // Have to do object manipulation bs to satisfy the rust compiler
                let other_object: SolarObject = (list_of_solar_objects.get(ii).unwrap()).clone();
                let force_to_add = list_of_solar_objects.get_mut(i).unwrap().gravity_on(&other_object);
                list_of_solar_objects.get_mut(i).unwrap().net_force += force_to_add;
            }
        }

        // Update each's momentum
        list_of_solar_objects.iter_mut().for_each(|obj| {
            obj.momentum += obj.net_force * DT;
        });

        // Update each's position
        list_of_solar_objects.iter_mut().for_each(|obj| {
            obj.position += obj.momentum / obj.mass() * DT;
        });

        // Check for mergers
        for i in 0..list_of_solar_objects.len()-1 {
            for ii in i+1..list_of_solar_objects.len() {
                if list_of_solar_objects.get(i).unwrap().should_merge_with(list_of_solar_objects.get(ii).unwrap()) {
                    let other_object: SolarObject = (list_of_solar_objects.get(ii).unwrap()).clone();
                    let object: &mut SolarObject = list_of_solar_objects.get_mut(i).unwrap();
                    let og_mass: f64 = object.mass();

                    // Update the new object's position and momentum to be the weighted average of the two original objects based on mass
                    object.position = (object.position*og_mass + other_object.position*other_object.mass()) * (1./(og_mass + other_object.mass()));
                    object.density = (object.density*og_mass + other_object.density*other_object.mass()) * (1./(og_mass + other_object.mass()));

                    // Update radius such that mass is conserved
                    object.radius = ((3./(4.*PI))/((1./og_mass) * object.density)).cbrt();

                    // Conserve momentum
                    object.momentum += other_object.momentum;

                    // Note collision for body counting
                    *num_collisions += 1;

                    // Mark object for deletion
                    list_of_solar_objects.get_mut(ii).unwrap().is_deleted = true;
                }
            }
        }

        // If an object has moved more than 15AU away, mark it as a flyaway and slate it for deletion
        list_of_solar_objects.iter_mut().for_each(|obj| {
            if obj.position.length() > 15. * AU {
                obj.is_deleted = true;
                *num_flyaways += 1;
            }
        });

        // Remove all deleted objects from the list
        let mut i = 0;
        let mut max = list_of_solar_objects.len();
        while i < max {
            i += 1; // Must do this to prevent underflows
            if list_of_solar_objects.get(i-1).unwrap().is_deleted {
                list_of_solar_objects.remove(i-1);
                i -= 1;
                max -= 1;
            }
        }
    }

    // Original solar object count, used to account for all objects
    let og_obj_count = list_of_solar_objects.len();

    // Run for 100 years at most. Any objects still left then are assumed to be in a stable orbit
    while current_time < 100.*31557600. {
        // Simulate each object's movement and changes
        for _i in 0..1000 {
            do_single_frame(&mut list_of_solar_objects, &mut num_flyaways, &mut num_collisions, &mut all_poss);
            current_time += DT;
        }

        // Delete all merged objects / flyaways
        list_of_solar_objects.iter().for_each(|obj_1_pos| {
            if !obj_1_pos.is_deleted {
                all_poss.get_mut(obj_1_pos.index).unwrap().push(obj_1_pos.position);
            }
        });
        
        // Kill program if only one object remains
        if list_of_solar_objects.len() == 1 { break }

        // If the sum of objects removed and objects remaining is inconsistent with the number of starting objects, kill simulation
        // println!("{} sum, {} flyaways, {} collided, {} remaining", num_flyaways+num_collisions+list_of_solar_objects.len(), num_flyaways, num_collisions, list_of_solar_objects.len());
        if num_flyaways+num_collisions+list_of_solar_objects.len() != og_obj_count {
            println!("Non-conservative object count of {}", num_flyaways+num_collisions+list_of_solar_objects.len());
            eprintln!("Non-conservative object count of {}", num_flyaways+num_collisions+list_of_solar_objects.len());
            break;
        }
    }

    // To export motion data, I print the positions to stdout and capture that with a bash pipe.
    // To print the summaries, it must go through the stderr to not get captured with the motion data.
    let num_suns = list_of_solar_objects.iter().filter(|&obj| obj.object_type == ObjectType::Sun).count();
    let num_earths = list_of_solar_objects.iter().filter(|&obj| obj.is_earth).count();

    // This prints it in a human- or javascript-readable format, as a stringified dictionary
    // eprintln!("suns: {}, earths: {}, flyaways: {}, collisions: {}, remaining: {}, end_time: {}, orbit_tilt: {}, orbit_inclination: {}, offset: ({}, {}), initial_velocity: ({}, {}, {}), seed: {}",
    //     num_suns,
    //     num_earths,
    //     num_flyaways,
    //     num_collisions,
    //     list_of_solar_objects.len(),
    //     current_time/31557600.,
    //     _second_system_tilt,
    //     _second_system_rotation,
    //     second_system_offset.x,
    //     second_system_offset.y,
    //     i_velocity.x,
    //     i_velocity.z,
    //     i_velocity.y,
    //     seed
    // );
    
    // This prints it as a csv to be imported to excel or similar
    eprintln!("{},{},{},{},{},{},{},{},{},{},{},{},{},{}", 
        num_suns,
        num_earths,
        num_flyaways,
        num_collisions,
        list_of_solar_objects.len(),
        current_time/31557600.,
        _second_system_tilt,
        _second_system_rotation,
        second_system_offset.x,
        second_system_offset.y,
        i_velocity.x,
        i_velocity.z,
        i_velocity.y,
        seed
    );

    // Print the motion data of each object (until death), for export to gnuplot for visualizations.
    let mut temp_counter: usize = 0;
    all_poss.iter().for_each(|obj_1_pos| {
        obj_1_pos.iter().for_each(|f| {
            println!("{} {} {}", /* temp_counter, */ f.x, f.y, f.z);
        });
        println!();
        temp_counter += 1;
    });
}

const THREADS: usize = 1;
const NUM_SIMULATIONS: usize = 1;

fn main() {
    // Run in THREADS threads as each simulation is single-threaded.
    // Only effective when running many simulations.
    let mut threads_list: Vec<std::thread::JoinHandle<()>> = vec![];
    for _i in 0..THREADS {
        // Spawn thread with a single list of simulations
        let t = std::thread::spawn(move || {
            // Get rng seed from current time, with offset from thread number so each thread is different
            let rng_seed = match std::time::SystemTime::now().duration_since(SystemTime::UNIX_EPOCH) {
                Ok(n) => n.as_millis() * 1000 + _i as u128 * 3049840,
                Err(_) => 0
            };

            // Construct rng object
            let mut temp: rand::prelude::SmallRng = rand::prelude::SmallRng::seed_from_u64(rng_seed as u64);
            
            for _i in 0..NUM_SIMULATIONS/THREADS {
                // Change axial tilt of the incident solar system
                let tilt: f64 = rand::RngExt::random_range(&mut temp, -PI..PI);
                let rotation: f64 = rand::RngExt::random_range(&mut temp, -PI..PI);

                // 20 is chosen arbitrarily, must only be *enough* for all the planets
                let mut planet_phases: Vec<f64> = rand::RngExt::random_iter::<f64>(&mut temp).take(20).collect();

                // Randomly offset the incident solar system in the xy-place
                let offset = Vector {
                    x: rand::RngExt::random_range(&mut temp, -3.0..3.0) * AU,
                    y: rand::RngExt::random_range(&mut temp, -3.0..3.0) * AU,
                    z: 5.5 * AU
                };

                // Give the incident system a random velocity
                let i_velocity = Vector {
                    x: rand::RngExt::random_range(&mut temp, -1500_f64..1500_f64),
                    y: rand::RngExt::random_range(&mut temp, -1500_f64..1500_f64),
                    z: rand::RngExt::random_range(&mut temp, -4000_f64..1500_f64),
                };

                // Run simulation with config
                do_single_simulation(tilt, rotation, &mut planet_phases, offset, i_velocity, rng_seed);
            }
        });
        threads_list.push(t);
    }

    // Wait for all threads to complete before exiting the program.
    for t in threads_list {
        let _ = t.join();
    }
}
