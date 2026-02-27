
mod nivision;
use crate::nivision::*;

use std::{
	ffi::{CString, c_char, c_void},
	io::{self, Read},
	path::PathBuf,
	ptr, slice,
};

use std::f32::consts::PI;

// Bilinear interpolation helper
fn bilinear(src: &[f32], n: usize, x: f32, y: f32) -> f32 {
	let x0 = x.floor() as isize;
	let y0 = y.floor() as isize;
	let x1 = x0 + 1;
	let y1 = y0 + 1;

	// Clamp bounds
	if x0 < 0 || y0 < 0 || x1 >= n as isize || y1 >= n as isize {
		return 0.0;
	}

	let dx = x - x0 as f32;
	let dy = y - y0 as f32;

	let idx = |xx: isize, yy: isize| -> f32 { src[(yy as usize) * n + (xx as usize)] };

	let v00 = idx(x0, y0);
	let v01 = idx(x0, y1);
	let v10 = idx(x1, y0);
	let v11 = idx(x1, y1);

	let vx0 = v00 + dx * (v10 - v00);
	let vx1 = v01 + dx * (v11 - v01);

	vx0 + dy * (vx1 - vx0)
}

// Euclidean distance (hypot)
fn hypot(x: f32, y: f32) -> f32 {
	let (mut x, mut y) = (x.abs(), y.abs());
	if x < y {
		std::mem::swap(&mut x, &mut y);
	}
	if x == 0.0 {
		0.0
	} else {
		let r = y / x;
		x * (1.0 + r * r).sqrt()
	}
}

// Log-polar transform
fn log_polar_transform(src: &[f32], dst: &mut [f32], n: usize) {
	let cx = (n as f32 - 1.0) * 0.5;
	let cy = (n as f32 - 1.0) * 0.5;
	let max_radius = hypot(cx, cy);
	let log_max_r = (max_radius + 1.0).ln();

	for j in 0..n {
		let theta = j as f32 * (2.0 * PI / n as f32);
		for i in 0..n {
			// Compute log radius mapping
			let rho = (max_radius * (i as f32) / (n as f32 - 1.0) + 1.0).ln();
			let r = max_radius * rho.exp() / log_max_r.exp();

			// Convert to Cartesian
			let x = cx + r * theta.cos();
			let y = cy + r * theta.sin();

			dst[j * n + i] = bilinear(src, n, x, y);
		}
	}
}

fn main() {
	println!("Hello, Polar Transform!");

	unsafe {
		// Create the image
		let src = imaqCreateImage(ImageType_enum_IMAQ_IMAGE_SGL, 0);

		// File name to load from current folder
		let filename = "LogPolarE.apd";

		// Build path relative to current working directory
		let path = PathBuf::from(filename)
			.canonicalize()
			.unwrap_or_else(|_| PathBuf::from(filename)) // fallback: use relative path if not found yet
			.to_string_lossy()
			.to_string();

		// Convert to C string
		let c_path = CString::new(path).expect("CString::new failed");
		let c_path_ptr: *const c_char = c_path.as_ptr();

		// Load image
		let result = imaqReadFile(src, c_path_ptr, ptr::null_mut(), ptr::null_mut());
		if result == 0 {
			panic!("unable to open LogPolarE.apd image!");
		}
		imaqSetWindowThreadPolicy(WindowThreadPolicy_enum_IMAQ_SEPARATE_THREAD);
		imaqDisplayImage(src, 0, 1);

		/*
				let mut info: ImageInfo_struct = std::mem::zeroed();
				if imaqGetImageInfo(src, &mut info) == 0 {
					panic!("imaqGetImageInfo failed");
				}
				let src_step = info.pixelsPerLine * 4; // U16 -> 2 bytes per pixel
				let p_src = info.imageStart as *const f32;
		*/
		let (mut cols, mut rows) = (0, 0);

		let arr = imaqImageToArray(src, imaqMakeRect(0, 0, i32::MAX, i32::MAX), &mut cols, &mut rows);

		if arr.is_null() {
			panic!("imaqImageToArray returned null");
		}

		let pixel_count = (cols * rows) as usize;
		let raw = slice::from_raw_parts(arr as *const f32, pixel_count);

		let n = cols as usize;
		let mut dst = vec![0.0f32; n * n];
		log_polar_transform(raw, &mut dst, n);

		let polar = imaqCreateImage(ImageType_enum_IMAQ_IMAGE_SGL, 0);
		imaqArrayToImage(polar, dst.as_ptr() as *const c_void, n as i32, n as i32);
		imaqDisplayImage(polar, 1, 1);

		println!("Press Enter to continue...");
		let _ = io::stdin().read(&mut [0]);
	}
}
