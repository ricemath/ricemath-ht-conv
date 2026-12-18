\name{horizontal_plate_lower_hot_nusselt}
\alias{horizontal_plate_lower_hot_nusselt}
\alias{horizontal_plate_lower_hot_nusselt_f32}
\title{horizontal_plate_lower_hot_nusselt}
\description{
Tells you how well heat moves for a flat plate that lies flat, when the hot side faces down or the cold side faces up. Heat moves less well in this case.
}
\usage{
horizontal_plate_lower_hot_nusselt(ra)
horizontal_plate_lower_hot_nusselt_f32(ra)
}
\arguments{
\item{ra}{Input of horizontal_plate_lower_hot_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
