\name{inclined_plate_gravity}
\alias{inclined_plate_gravity}
\alias{inclined_plate_gravity_f32}
\title{inclined_plate_gravity}
\description{
Gives the part of gravity that acts along a plate that is not vertical.
}
\usage{
inclined_plate_gravity(g, angle)
inclined_plate_gravity_f32(g, angle)
}
\arguments{
\item{g}{Input of inclined_plate_gravity. See the README for its unit and limits.}
\item{angle}{Input of inclined_plate_gravity. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
