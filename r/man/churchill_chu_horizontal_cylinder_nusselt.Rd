\name{churchill_chu_horizontal_cylinder_nusselt}
\alias{churchill_chu_horizontal_cylinder_nusselt}
\alias{churchill_chu_horizontal_cylinder_nusselt_f32}
\title{churchill_chu_horizontal_cylinder_nusselt}
\description{
Tells you how well heat moves between a horizontal rod or pipe and the still fluid around it. Use it for a hot pipe in a room.
}
\usage{
churchill_chu_horizontal_cylinder_nusselt(ra, pr)
churchill_chu_horizontal_cylinder_nusselt_f32(ra, pr)
}
\arguments{
\item{ra}{Input of churchill_chu_horizontal_cylinder_nusselt. See the README for its unit and limits.}
\item{pr}{Input of churchill_chu_horizontal_cylinder_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
